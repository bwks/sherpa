#!/bin/bash
#
# Builds a node of lab sherpa-dev in one of two roles, from SHERPA_DEV_ROLE in its
# provision/<node>.env:
#   server      a Sherpa dev server (dev01, dev02): toolchains, the sherpa and sherpa-docs
#               checkouts, and a Sherpa server installed with the checkout's own installer;
#   controller  the controller node (ctl01), where the bus and the host agent run: pass-cli,
#               Docker, Claude Code, the sherpa checkout and agent-bus built from it.
# Runs as the node's login user, the account of the Sherpa user who owns the lab, through the SSH
# provisioner; safe to run again with `sherpa provision`.

set -euo pipefail

CODE_DIR="${HOME}/code/rust"
MISE="${HOME}/.local/bin/mise"
REPOS=(bwks/sherpa bwks/sherpa-docs)
SHERPA_CHECKOUT="${CODE_DIR}/sherpa"
SHERPA_BASE="/opt/sherpa"
# The server's service account, made by the installer: a system uid with no login.
SERVICE_ACCOUNT="sherpa"
# Groups the login joins, so it runs the libvirt and Docker integration tests and the lab tooling
# as itself, as the service account does.
LOGIN_GROUPS=(docker libvirt kvm)
CLOUD_INIT_SUDOERS="/etc/sudoers.d/90-cloud-init-users"
CLI_CA_CERT="${HOME}/.sherpa/config/server.crt"
# Login shells load ~/.env.d/, so `sherpa login` finds the account here too.
ACCOUNT_ENV="${HOME}/.env.d/sherpa-account.env"
SHERPA_ACCOUNT="dev"
SERVER_IP=""
ROLE="${SHERPA_DEV_ROLE:?set by provision/<node>.env}"
# Each dev server's lab management ranges, from its own provision/<node>.env, apart from the
# host's defaults (172.31.0.0/16, fd00:b00b::/48) and from each other's, so no two overlap on
# the host or on a tailnet. `init` writes them only with a new config. Set in main for a server.
MANAGEMENT_PREFIX_IPV4=""
MANAGEMENT_PREFIX_IPV6=""
SHERPA_CONFIG="${SHERPA_BASE}/config/sherpa.toml"
# System libraries and compilers. Developer tools come from mise, set in provision/mise.toml for
# a server and provision/ctl01-mise.toml for the controller.
SERVER_APT_PACKAGES=(
    build-essential pkg-config libvirt-dev clang llvm libelf-dev
    git jq rsync curl
)
# The controller builds only agent-bus, and runs the bus container on Ubuntu's Docker.
CONTROLLER_APT_PACKAGES=(
    build-essential pkg-config clang cmake
    git jq rsync curl docker.io
)
APT_PACKAGES=()
# The controller node's SSH key, copied by the provisioner from the lab directory, where
# tests/environments/dev/lab.sh makes it. Every server trusts the public key, so the controller
# starts guest agents over SSH; only the controller has the private key.
CONTROLLER_KEY_PUB="${HOME}/.ssh/ctl01_ed25519.pub"
CONTROLLER_SSH_CONFIG="${HOME}/.ssh/config"
# The lab's dev servers, by the names the lab DNS answers. Their host keys change when they are
# rebuilt, so the controller accepts a new server's key and refuses a changed one.
CONTROLLER_SSH_HOSTS="dev*"
AGENT_BUS_BIN="${HOME}/.local/bin/agent-bus"
PASS_CLI="${HOME}/.local/bin/pass-cli"
PASS_CLI_INSTALLER="https://proton.me/download/pass-cli/install.sh"
# Claude Code plugins for the guest agents, at a pinned commit. The marketplace is a local clone:
# a marketplace source can name a branch or a tag but not a commit, and this repository has no
# tags. Claude Code loads the plugin in place from the clone.
CLAUDE_PLUGIN_REPO="https://github.com/morganlinton/BeautifulRust.git"
CLAUDE_PLUGIN_COMMIT="edd3e86087eda07983251056508fe3b8856d85d7"
CLAUDE_PLUGIN_DIR="${HOME}/.local/share/claude-marketplaces/BeautifulRust"
# The placeholders in provision/ctl01-git.env.example, which the controller refuses as its
# commit identity.
GIT_EXAMPLE_NAME="Your Name"
GIT_EXAMPLE_EMAIL="you@example.com"

log() {
    echo "==> $*"
}

apt_install() {
    local attempt
    # The Ubuntu archive is sometimes mid-sync and serves an index of the wrong size.
    for attempt in 1 2 3 4 5; do
        if sudo apt-get update -qq && \
            sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq "${APT_PACKAGES[@]}"; then
            return 0
        fi
        log "apt failed (attempt ${attempt}), retrying in 30s"
        sleep 30
    done
    return 1
}

# Runs a command up to 5 times, 30s apart, logging each failure. GitHub release downloads, which
# the mise installer and `mise install` make, sometimes answer with an HTTP 504.
retry() {
    local attempt
    for attempt in 1 2 3 4 5; do
        if "$@"; then
            return 0
        fi
        log "'$*' failed (attempt ${attempt}), retrying in 30s"
        sleep 30
    done
    return 1
}

run_mise_installer() {
    curl -fsSL --retry 5 --retry-all-errors --retry-delay 10 https://mise.run | sh
}

# Installs mise and the tools in ~/.config/mise/config.toml, which the provisioner copies from
# provision/mise.toml, and puts them on the PATH of login shells and of this script.
install_tools() {
    if [ ! -x "${MISE}" ]; then
        log "Installing mise"
        retry run_mise_installer
    fi
    log "Installing tools with mise"
    # provision/sccache.env sets RUSTC_WRAPPER=sccache, but mise builds cargo:bpf-linker with
    # cargo, possibly before sccache is installed, so that build runs without the wrapper.
    retry env -u RUSTC_WRAPPER "${MISE}" install --yes
    local profile="${HOME}/.profile"
    # The provisioner's ~/.env.d loader goes in ~/.bash_profile when it exists, so does this.
    if [ -f "${HOME}/.bash_profile" ]; then
        profile="${HOME}/.bash_profile"
    fi
    local activate="eval \"\$(\$HOME/.local/bin/mise activate bash --shims)\""
    if ! grep -qxF "${activate}" "${profile}"; then
        echo "${activate}" >> "${profile}"
    fi
    eval "$("${MISE}" activate bash --shims)"
}

# git authenticates through `gh auth git-credential`, which takes GH_TOKEN from the environment
# of each git command. GH_TOKEN here, and in ~/.env.d/github.env, is the read-only token
# (provision/github.env fills it from GH_TOKEN_RO on the host): fetches and clones work, a push
# is refused by GitHub. A push works only in an agent-bus --github task, whose Claude Code has the
# write token as GH_TOKEN, sent by the host for that agent and held in its memory, never on disk.
setup_git() {
    if [ -z "${GH_TOKEN:-}" ]; then
        echo "GH_TOKEN is not set; bring the lab up with GH_TOKEN_RO (the read-only token) in your environment" >&2
        exit 1
    fi
    gh auth setup-git
    # Commit as the token's GitHub account, with its no-reply address. GET /user needs no
    # permission beyond the token itself, so the read-only token is enough.
    local login id name
    login="$(gh api user --jq .login)"
    id="$(gh api user --jq .id)"
    name="$(gh api user --jq '.name // .login')"
    git config --global user.name "${name}"
    git config --global user.email "${id}+${login}@users.noreply.github.com"
    git config --global init.defaultBranch main
    git config --global pull.ff only
}

clone_repos() {
    local repo dir
    mkdir -p "${CODE_DIR}"
    for repo in "${REPOS[@]}"; do
        dir="${CODE_DIR}/${repo#*/}"
        if [ -d "${dir}/.git" ]; then
            # Never touch work in progress; only fetch.
            log "Fetching ${repo}"
            git -C "${dir}" fetch --prune origin
        else
            log "Cloning ${repo}"
            git clone "https://github.com/${repo}.git" "${dir}"
        fi
        # mise refuses to run tools from a checkout with an untrusted mise.toml.
        if [ -f "${dir}/mise.toml" ]; then
            "${MISE}" trust "${dir}/mise.toml"
        fi
    done
}

# git on the controller authenticates through `gh auth git-credential` too, with whatever GH_TOKEN
# pass-cli gives the command: the controller keeps no GitHub token on disk, so a git command
# outside `pass-cli run` reaches only public repositories. It commits as the user, with the name
# and email in provision/ctl01-git.env, which the user fills from its .example and which is not in
# the repository; check_git_identity checks them first.
setup_git_controller() {
    git config --global user.name "${GIT_USER_NAME}"
    git config --global user.email "${GIT_USER_EMAIL}"
    git config --global credential.https://github.com.helper ''
    git config --global --add credential.https://github.com.helper '!gh auth git-credential'
    git config --global init.defaultBranch main
    git config --global pull.ff only
}

# The sherpa checkout's pre-commit hook and the tools it runs: the hook from .githooks, and the
# tools in the checkout's mise.toml, which clone_repos trusts, such as rusty-lints. Neither
# changes the checkout's files or branch, so running it again leaves the work in it as it is.
setup_sherpa_checkout() {
    log "Enabling the pre-commit hook and installing the tools of the sherpa checkout"
    git -C "${SHERPA_CHECKOUT}" config core.hooksPath .githooks
    (
        cd "${SHERPA_CHECKOUT}"
        retry env -u RUSTC_WRAPPER "${MISE}" install --yes
    )
}

# The controller's checkout: the pre-commit hook, and of the checkout's tools only rusty-lints,
# which the hook runs. The controller builds agent-bus and nothing that needs the others.
setup_controller_checkout() {
    log "Enabling the pre-commit hook and installing rusty-lints in the sherpa checkout"
    git -C "${SHERPA_CHECKOUT}" config core.hooksPath .githooks
    (
        cd "${SHERPA_CHECKOUT}"
        retry "${MISE}" install --yes github:bwks/rusty-lints
    )
}

# Stops before any change unless provision/ctl01-git.env gave the controller's commit identity,
# GIT_USER_NAME and GIT_USER_EMAIL, other than the placeholders of its .example.
check_git_identity() {
    if [ -z "${GIT_USER_NAME:-}" ] || [ -z "${GIT_USER_EMAIL:-}" ]; then
        echo "GIT_USER_NAME and GIT_USER_EMAIL must be set in provision/ctl01-git.env, ctl01's commit identity; copy it from provision/ctl01-git.env.example (see README.md)" >&2
        exit 1
    fi
    if [ "${GIT_USER_NAME}" = "${GIT_EXAMPLE_NAME}" ] || [ "${GIT_USER_EMAIL}" = "${GIT_EXAMPLE_EMAIL}" ]; then
        echo "provision/ctl01-git.env still has the example's name or email: set your own" >&2
        exit 1
    fi
}

# Proton Pass's CLI, which holds the controller's secrets, in ~/.local/bin, installed once with
# Proton's installer. The user logs it in with a personal access token; see README.md.
install_pass_cli() {
    if [ -x "${PASS_CLI}" ]; then
        log "pass-cli already installed"
        return 0
    fi
    log "Installing pass-cli"
    local installer
    installer="$(mktemp)"
    curl -fsSL --retry 5 --retry-all-errors --retry-delay 10 -o "${installer}" "${PASS_CLI_INSTALLER}"
    PROTON_PASS_CLI_INSTALL_DIR="$(dirname "${PASS_CLI}")" bash "${installer}"
    rm -f "${installer}"
}

# agent-bus, with the record, built from the checkout as it is, into ~/.local/bin. Running it
# again builds what the checkout holds then: pull it first to update agent-bus.
build_agent_bus() {
    log "Building agent-bus"
    (
        cd "${SHERPA_CHECKOUT}"
        cargo build --release --quiet -p agent-bus
        install -D -m 755 target/release/agent-bus "${AGENT_BUS_BIN}"
    )
}

# The controller reaches the dev servers by name, with the key the provisioner copied in, and
# trusts each server's host key from its first connection on. A rebuilt server has a new host
# key, which ssh refuses until its old one is removed with `ssh-keygen -R <node>`.
configure_controller_ssh() {
    if [ ! -f "${HOME}/.ssh/id_ed25519" ] || [ ! -f "${HOME}/.ssh/id_ed25519.pub" ]; then
        echo "${HOME}/.ssh/id_ed25519 is missing: bring the lab up with tests/environments/dev/lab.sh, which makes the controller's key" >&2
        exit 1
    fi
    chmod 600 "${HOME}/.ssh/id_ed25519"
    local host_line="Host ${CONTROLLER_SSH_HOSTS}"
    touch "${CONTROLLER_SSH_CONFIG}"
    chmod 600 "${CONTROLLER_SSH_CONFIG}"
    if ! grep -qxF "${host_line}" "${CONTROLLER_SSH_CONFIG}"; then
        log "Accepting new host keys for ${CONTROLLER_SSH_HOSTS}"
        printf '%s\n    StrictHostKeyChecking accept-new\n' "${host_line}" >> "${CONTROLLER_SSH_CONFIG}"
    fi
}

# Claude Code on the controller signs in with CLAUDE_CODE_OAUTH_TOKEN, which `mise run claude`
# loads through pass-cli, so it skips the first-run login.
configure_claude_onboarding() {
    local state="${HOME}/.claude.json"
    if [ ! -f "${state}" ]; then
        echo '{}' > "${state}"
    fi
    jq '.hasCompletedOnboarding = true' "${state}" > "${state}.tmp"
    mv "${state}.tmp" "${state}"
}

# Lets the controller log in, so it can start this server's guest agent: adds the controller's
# public key, which the provisioner copied in, to the login's authorized_keys.
trust_controller_key() {
    if [ ! -f "${CONTROLLER_KEY_PUB}" ]; then
        echo "${CONTROLLER_KEY_PUB} is missing: bring the lab up with tests/environments/dev/lab.sh, which makes the controller's key" >&2
        exit 1
    fi
    local key authorized="${HOME}/.ssh/authorized_keys"
    key="$(cat "${CONTROLLER_KEY_PUB}")"
    touch "${authorized}"
    chmod 600 "${authorized}"
    if ! grep -qxF "${key}" "${authorized}"; then
        log "Trusting the controller's SSH key"
        echo "${key}" >> "${authorized}"
    fi
}

# Zensical for building sherpa-docs (`zensical build`, `zensical serve`), as a uv tool in
# ~/.local/bin, at the version pinned in the docs' requirements.txt. Running it again picks up a
# changed version. It runs on a uv-managed Python 3.15, never the system python3.
install_docs_tools() {
    log "Installing zensical for sherpa-docs"
    uv tool install --quiet --managed-python --python 3.15 zensical --with-requirements "${CODE_DIR}/sherpa-docs/requirements.txt"
}

# The beautiful-rust skills (rust-best-practices, rust-review, rust-port) for Claude Code, from
# the clone checked out at CLAUDE_PLUGIN_COMMIT. Running it again moves the clone to that commit;
# adding the marketplace and installing the plugin again are no-ops.
install_claude_plugins() {
    log "Installing the beautiful-rust Claude Code plugin"
    if [ ! -d "${CLAUDE_PLUGIN_DIR}/.git" ]; then
        git clone --quiet "${CLAUDE_PLUGIN_REPO}" "${CLAUDE_PLUGIN_DIR}"
    fi
    git -C "${CLAUDE_PLUGIN_DIR}" fetch --quiet origin
    git -C "${CLAUDE_PLUGIN_DIR}" checkout --quiet --detach "${CLAUDE_PLUGIN_COMMIT}"
    claude plugin marketplace add "${CLAUDE_PLUGIN_DIR}"
    claude plugin install beautiful-rust@beautiful-rust
}

# Claude Code attribution as on the host: commits keep the default Co-Authored-By trailer, pull
# requests get no footer and nothing links to a session. Merged into the settings, so the plugin
# entries stay.
configure_claude_attribution() {
    local settings="${HOME}/.claude/settings.json"
    log "Setting the Claude Code attribution"
    mkdir -p "$(dirname "${settings}")"
    if [ ! -f "${settings}" ]; then
        echo '{}' > "${settings}"
    fi
    jq '.attribution = {"pr": "", "sessionUrl": false}' "${settings}" > "${settings}.tmp"
    mv "${settings}.tmp" "${settings}"
}

# Stops before any change when the login is the wrong account. A login `sherpa` means the owner
# got no account of their own, or the guest was built before the login moved off `sherpa`; it
# must be rebuilt. A login named like the server's own Sherpa user would lose its authorized_keys to
# allow_lab_jump.
check_login() {
    local login
    login="$(id -un)"
    if [ "${login}" = "${SERVICE_ACCOUNT}" ]; then
        echo "The login is ${SERVICE_ACCOUNT}, which must be the server's no-login service account." >&2
        echo "Bring the lab up as a Sherpa user whose name can be a login on lab nodes, with a device" >&2
        echo "password set; a guest built with the ${SERVICE_ACCOUNT} login must be destroyed and rebuilt." >&2
        exit 1
    fi
    if [ "${login}" = "${SHERPA_ACCOUNT}" ]; then
        echo "The login is ${SHERPA_ACCOUNT}, the name of the server's own Sherpa user and its jump account." >&2
        echo "Bring the lab up as a Sherpa user with another name." >&2
        exit 1
    fi
}

# Removes the first-boot `sherpa` account that a node built by an older Sherpa has (uid 1000, a
# home, sudo), so the installer creates the real service account. Only before the server is installed:
# with /opt/sherpa present, or `sherpa` already a system account, it does nothing.
retire_login_sherpa() {
    if [ -e "${SHERPA_BASE}" ] || ! id -u "${SERVICE_ACCOUNT}" >/dev/null 2>&1 || \
        [ "$(id -u "${SERVICE_ACCOUNT}")" -lt 1000 ]; then
        return 0
    fi
    log "Removing the first-boot ${SERVICE_ACCOUNT} account before the install"
    if sudo test -f "${CLOUD_INIT_SUDOERS}"; then
        # The file also holds the login's rule: drop only the sherpa lines, and check the result
        # before it replaces the file.
        local staged
        staged="$(sudo mktemp)"
        { sudo cat "${CLOUD_INIT_SUDOERS}" | \
            grep -vE "^(${SERVICE_ACCOUNT}[[:space:]]|# User rules for ${SERVICE_ACCOUNT}\$)" || true; } | \
            sudo tee "${staged}" >/dev/null
        sudo chmod 440 "${staged}"
        sudo visudo -cqf "${staged}"
        sudo mv "${staged}" "${CLOUD_INIT_SUDOERS}"
    fi
    sudo userdel --remove "${SERVICE_ACCOUNT}"
}

# Fails unless `sherpa` is the installer's service account: a system uid, no login shell, no
# sudo and no SSH key. A check, not a fix: it reports a guest whose account was made another way.
assert_service_account() {
    local problems=()
    if [ "$(id -u "${SERVICE_ACCOUNT}")" -ge 1000 ]; then
        problems+=("uid $(id -u "${SERVICE_ACCOUNT}") is not a system uid")
    fi
    local shell home
    shell="$(getent passwd "${SERVICE_ACCOUNT}" | cut -d: -f7)"
    home="$(getent passwd "${SERVICE_ACCOUNT}" | cut -d: -f6)"
    if [ "${shell}" != "/usr/sbin/nologin" ]; then
        problems+=("shell is ${shell}")
    fi
    if id -nG "${SERVICE_ACCOUNT}" | tr ' ' '\n' | grep -qx sudo; then
        problems+=("member of sudo")
    fi
    if sudo grep -rqsE "^${SERVICE_ACCOUNT}[[:space:]]" /etc/sudoers /etc/sudoers.d; then
        problems+=("has a sudoers rule")
    fi
    if sudo test -e "${home}/.ssh/authorized_keys"; then
        problems+=("has ${home}/.ssh/authorized_keys")
    fi
    if [ "$(stat -c %U "${SHERPA_BASE}/db")" != "${SERVICE_ACCOUNT}" ]; then
        problems+=("does not own ${SHERPA_BASE}/db")
    fi
    if [ "${#problems[@]}" -gt 0 ]; then
        echo "${SERVICE_ACCOUNT} is not the server's service account:" >&2
        printf '  %s\n' "${problems[@]}" >&2
        exit 1
    fi
}

# The installer adds the login to the `sherpa` group; these are for running the integration tests
# and the lab tooling without sudo. The groups apply from the login's next session.
join_login_groups() {
    local group login
    login="$(id -un)"
    for group in "${LOGIN_GROUPS[@]}"; do
        if ! id -nG "${login}" | tr ' ' '\n' | grep -qx "${group}"; then
            log "Adding ${login} to ${group}"
            sudo usermod -aG "${group}" "${login}"
        fi
    done
}

install_sherpa_server() {
    if [ -x "${SHERPA_BASE}/bin/sherpad" ]; then
        log "Sherpa server already installed"
        return 0
    fi
    log "Installing the Sherpa server on ${SERVER_IP}"
    sudo SHERPA_SERVER_IPV4="${SERVER_IP}" bash "${CODE_DIR}/sherpa/scripts/sherpa_install.sh"
}

# Random, with every character class the server's password rules ask for.
new_password() {
    echo "$(openssl rand -hex 20)Sx_"
}

# Passwords and an SSH key for the server's accounts, made once and kept only in the guest.
create_account_settings() {
    if [ ! -f "${HOME}/.ssh/id_ed25519" ]; then
        ssh-keygen -q -t ed25519 -N "" -C "${SHERPA_ACCOUNT}@sherpa-dev" -f "${HOME}/.ssh/id_ed25519"
    fi
    if [ -f "${ACCOUNT_ENV}" ]; then
        return 0
    fi
    log "Creating the server account settings in ${ACCOUNT_ENV}"
    mkdir -p "$(dirname "${ACCOUNT_ENV}")"
    (
        umask 077
        cat > "${ACCOUNT_ENV}" << EOF
SHERPA_ADMIN_PASSWORD=$(new_password)
SHERPA_USER_NAME=${SHERPA_ACCOUNT}
SHERPA_USER_PASSWORD=$(new_password)
SHERPA_USER_IS_ADMIN=yes
SHERPA_USER_SSH_KEY=${HOME}/.ssh/id_ed25519.pub
EOF
    )
}

# Creates the server's config and accounts without prompts, from the account settings. `init`
# keeps an existing config, SSH identity and accounts, so it runs every time.
init_sherpa_server() {
    log "Initializing the Sherpa server"
    # init runs as the service account, which cannot enter the login's home, so it reads the
    # public key from a copy outside it.
    local staged_key
    staged_key="$(mktemp)"
    cp "${HOME}/.ssh/id_ed25519.pub" "${staged_key}"
    chmod 644 "${staged_key}"
    # init opens the database, which a running server holds locked.
    sudo systemctl stop sherpad
    (
        set -a
        # shellcheck source=/dev/null
        source "${ACCOUNT_ENV}"
        set +a
        SHERPA_USER_SSH_KEY="${staged_key}" \
            SHERPA_MANAGEMENT_PREFIX_IPV4="${MANAGEMENT_PREFIX_IPV4}" \
            SHERPA_MANAGEMENT_PREFIX_IPV6="${MANAGEMENT_PREFIX_IPV6}" \
            sudo -u sherpa -H \
            --preserve-env=SHERPA_ADMIN_PASSWORD,SHERPA_USER_NAME,SHERPA_USER_PASSWORD,SHERPA_USER_IS_ADMIN,SHERPA_USER_SSH_KEY,SHERPA_MANAGEMENT_PREFIX_IPV4,SHERPA_MANAGEMENT_PREFIX_IPV6 \
            "${SHERPA_BASE}/bin/sherpad" init
    )
    rm -f "${staged_key}"
    sudo systemctl start sherpad
    assert_management_prefixes
}

# Fails unless the server's config holds this dev server's management prefixes: `init` keeps an
# existing config, so a server set up before keeps whatever prefixes it had.
assert_management_prefixes() {
    local expected
    for expected in "management_prefix_ipv4 = \"${MANAGEMENT_PREFIX_IPV4}\"" \
        "management_prefix_ipv6 = \"${MANAGEMENT_PREFIX_IPV6}\""; do
        if ! sudo grep -qxF "${expected}" "${SHERPA_CONFIG}"; then
            echo "${SHERPA_CONFIG} does not have: ${expected}" >&2
            echo "Destroy this server's labs, set it, and restart sherpad." >&2
            exit 1
        fi
    done
}

# The SSH config Sherpa writes for each lab reaches its nodes through the server as the Sherpa
# user (`ProxyJump dev@<server>`), which lab tests and SSH provisioners use. As on any Sherpa
# server, that user needs an OS account there with its key, and this login needs to trust the
# server's host key, which is read here rather than scanned over the network.
allow_lab_jump() {
    if ! id "${SHERPA_ACCOUNT}" >/dev/null 2>&1; then
        log "Creating the ${SHERPA_ACCOUNT} OS account for SSH jumps to lab nodes"
        sudo useradd --create-home --shell /bin/bash "${SHERPA_ACCOUNT}"
    fi
    local home
    home="$(getent passwd "${SHERPA_ACCOUNT}" | cut -d: -f6)"
    sudo install -d -m 700 -o "${SHERPA_ACCOUNT}" -g "${SHERPA_ACCOUNT}" "${home}/.ssh"
    sudo install -m 600 -o "${SHERPA_ACCOUNT}" -g "${SHERPA_ACCOUNT}" \
        "${HOME}/.ssh/id_ed25519.pub" "${home}/.ssh/authorized_keys"
    local known_hosts="${HOME}/.ssh/known_hosts"
    local entry
    entry="${SERVER_IP} $(cut -d' ' -f1,2 /etc/ssh/ssh_host_ed25519_key.pub)"
    touch "${known_hosts}"
    if ! grep -qxF "${entry}" "${known_hosts}"; then
        echo "${entry}" >> "${known_hosts}"
    fi
}

# Points the CLI at this server, trusting its own certificate, and logs in. sherpad writes the
# certificate to its private .certs when it first starts, so each attempt copies it out once it
# is there; on every run, so the copy follows the server.
login_sherpa_client() {
    mkdir -p "${HOME}/.sherpa/config"
    cat > "${HOME}/.sherpa/config/sherpa.toml" << EOF
server_ipv4 = "${SERVER_IP}"

[server_connection]
timeout_secs = 10
validate_certs = true
insecure = false
ca_cert_path = "${CLI_CA_CERT}"
EOF
    local attempt
    for attempt in $(seq 1 30); do
        if sudo test -f "${SHERPA_BASE}/.certs/server.crt" && \
            sudo install -m 644 -o "$(id -un)" -g "$(id -gn)" \
                "${SHERPA_BASE}/.certs/server.crt" "${CLI_CA_CERT}" && (
            set -a
            # shellcheck source=/dev/null
            source "${ACCOUNT_ENV}"
            set +a
            "${SHERPA_BASE}/bin/sherpa" login
        ); then
            return 0
        fi
        log "Server not ready (attempt ${attempt}), retrying in 5s"
        sleep 5
    done
    return 1
}

main() {
    check_login
    case "${ROLE}" in
        server) server_main ;;
        controller) controller_main ;;
        *)
            echo "SHERPA_DEV_ROLE is ${ROLE}: give server or controller" >&2
            exit 1
            ;;
    esac
}

server_main() {
    MANAGEMENT_PREFIX_IPV4="${SHERPA_MANAGEMENT_PREFIX_IPV4:?set by provision/<node>.env}"
    MANAGEMENT_PREFIX_IPV6="${SHERPA_MANAGEMENT_PREFIX_IPV6:?set by provision/<node>.env}"
    APT_PACKAGES=("${SERVER_APT_PACKAGES[@]}")
    trust_controller_key
    apt_install
    install_tools
    setup_git
    clone_repos
    setup_sherpa_checkout
    install_docs_tools
    install_claude_plugins
    configure_claude_attribution
    SERVER_IP="$(ip -4 -json route get 1.1.1.1 | jq -r '.[0].prefsrc')"
    retire_login_sherpa
    install_sherpa_server
    assert_service_account
    join_login_groups
    create_account_settings
    init_sherpa_server
    login_sherpa_client
    allow_lab_jump
    log "Done. Logged in to the Sherpa server on ${SERVER_IP} as ${SHERPA_ACCOUNT}"
}

controller_main() {
    APT_PACKAGES=("${CONTROLLER_APT_PACKAGES[@]}")
    REPOS=(bwks/sherpa)
    LOGIN_GROUPS=(docker)
    check_git_identity
    configure_controller_ssh
    apt_install
    install_tools
    setup_git_controller
    clone_repos
    setup_controller_checkout
    install_pass_cli
    build_agent_bus
    configure_claude_attribution
    configure_claude_onboarding
    join_login_groups
    log "Done. agent-bus is ${AGENT_BUS_BIN}; log pass-cli in to start the bus (see README.md)"
}

main "$@"
