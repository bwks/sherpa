# Sherpa dev servers

Two long-lived, identical Sherpa servers for development, `dev01` and `dev02`, and a controller
node, `ctl01`, the three nodes of one lab, `sherpa-dev`, built by the host's Sherpa from this
directory. Each dev server is a full Sherpa server, with `sherpad`, Docker and libvirt,
toolchains and checkouts, and runs one guest agent on the
[agent bus](../../../docs/architecture/AGENT_BUS.md), named as its node. Any task can go to
either. `ctl01` runs the bus, the host agent and the host's `agent-bus` commands (see
[Controller node](#controller-node)). Unlike the other environments they are not disposable:
Sherpa is developed, installed and tested inside the dev servers with root, without `sudo` on
the host.

| | dev01 | dev02 |
|---|---|---|
| Node and guest agent | `dev01` | `dev02` |
| NUMA node | 1 | 0 |
| vCPUs on host CPUs | sibling pairs 10/26 to 15/31 | sibling pairs 2/18 to 7/23 |
| QEMU and disk I/O threads | 9/25 | 1/17 |
| Left to the host | 8/24 | 0/16 |

The dev servers' two `[[nodes]]` entries in `manifest.toml` differ only in those rows; both use
the same provisioning files in `provision/`.

## Nodes

The dev servers:

| Setting | Value |
|---|---|
| Image | `ubuntu_linux` `26.04` (see [ubuntu-2604](../ubuntu-2604/README.md)) |
| Login | the lab owner's own account, with their device password, see [Login account](#login-account) |
| vCPUs | 12, as 1 socket × 6 cores × 2 threads, `host-passthrough` |
| Memory | 32 GiB, preferred on the VM's NUMA node |
| Disk | 300 GiB full copy, virtio, `cache = "none"`, `io = "native"` |
| Network | 4 virtio-net queues |

`ctl01` is on the same image and login, with 4 vCPUs, 8 GiB of memory and a 60 GiB disk, and no
CPU, NUMA or disk I/O pinning: its vCPUs float over the host's CPUs.

## Login account

Each node's login is the account of the host Sherpa user who brings the lab up (the lab owner),
with that user's SSH keys and device password, and not `sherpa`. Its name is
that Sherpa user's name: nothing in the repository names it. It has passwordless `sudo` and is in
the `sherpa`, `docker`, `libvirt` and `kvm` groups on the dev servers (`docker` only on `ctl01`), so the integration tests and the lab tooling
run as it. Sherpa's SSH config for the lab, `sherpa ssh`, the SSH provisioner, the agent-bus
tasks and `seed-images.sh` all follow it.

`sherpa` in the guest is the server's service account, as on any Sherpa install: a system uid,
shell `nologin`, no home, no `sudo` and no SSH key. It owns `/opt/sherpa` and runs `sherpad`.
Sherpa makes no `sherpa` login on a node, so the installer creates the real one. A guest built by
an older Sherpa has a first-boot `sherpa` login (uid 1000, with a home and `sudo`); setup deletes
it before the install.

The lab must be brought up by a Sherpa user whose name can be a login on lab nodes. The built-in
`sherpa-admin` and reserved names cannot start labs, and a user named `dev` would clash with the guest's own
jump account (see step 15 below). Setup refuses a login named `dev` or `sherpa` before it changes
anything.

## NUMA layout

The host has 32 threads in two NUMA nodes: node 0 is CPUs 0–7 and 16–23, node 1 is CPUs 8–15
and 24–31, where CPU `n` and `n + 16` are the two threads of one core. Each dev server takes one
NUMA node: 12 vCPUs on six whole cores, and one more core for QEMU's emulator and disk I/O threads.
The node's first core stays with the host, for `sherpad`, libvirt and Docker. The two dev servers never share a
core, a cache or a memory controller. `ctl01` is not pinned: its 4 vCPUs float over all the host's
CPUs, the dev servers' included, and its memory comes from either node.

Memory prefers the VM's own node (`numa.memory_mode = "preferred"`) and falls back to the other
node when it is full, rather than the host OOM killer ending the VM (#514), at the cost of slower
remote memory. `numactl -H` on the host shows each node's free memory. Other VMs on the host,
such as the release test environments, are not pinned and can take memory on either node. On another host,
change the `cpu`, `numa` and `boot_disk` pinning to match `lscpu -e`.

## Provisioning

`provision/setup.sh` runs through the SSH provisioner as the node's login, after the node is up,
in the role `SHERPA_DEV_ROLE` gives in the node's `provision/<node>.env`: `server` for the dev
servers, `controller` for `ctl01` (see [Controller node](#controller-node)). It is safe to run
again with `sherpa provision`. On a dev server it:

1. stops before any change when the login is `sherpa` or `dev` (see
   [Login account](#login-account)), then adds `ctl01`'s public key, which the provisioner copies
   to `~/.ssh/ctl01_ed25519.pub`, to the login's `authorized_keys`, so `ctl01` can start the
   node's guest agent (see [Controller SSH key](#controller-ssh-key));
2. installs system libraries and compilers with apt: `build-essential`, `libvirt-dev`, `clang`,
   `llvm` and others;
3. installs [mise](https://mise.jdx.dev) and the tools in `provision/mise.toml`, which the
   provisioner copies to `~/.config/mise/config.toml`: Rust stable with `rustfmt`, `clippy` and
   `llvm-tools`, nightly with `rust-src`, `bpf-linker` 0.10.2 for the eBPF program, at the host's version, `gh`, `shellcheck`, `bats`, `uv`, `sccache`,
   Claude Code and the `nats` CLI. mise follows the repository's `rust-toolchain.toml` files, and
   login shells put its tools on the `PATH`;
4. sets up git to authenticate with `GH_TOKEN` (the read-only token) through `gh`, committing as
   the token's GitHub account with its no-reply address;
5. clones `bwks/sherpa` and `bwks/sherpa-docs` into `~/code/rust/`. When they already exist it
   only fetches, so work in progress is never touched;
6. in `~/code/rust/sherpa`, sets `core.hooksPath` to `.githooks`, enabling the pre-commit hook,
   and installs the tools in the checkout's `mise.toml`, which it trusts, so `rusty-lints` and
   the checkout's other tools are on the `PATH` there. Running it again changes no file or branch
   of the checkout;
7. installs `zensical` with uv on a uv-managed Python 3.15 (never the system Python), as a tool
   on the `PATH`, at the version in sherpa-docs' `requirements.txt`, so `zensical build` and
   `zensical serve` work in `~/code/rust/sherpa-docs`;
8. installs the [beautiful-rust](https://github.com/morganlinton/BeautifulRust) Claude Code
   plugin (the `rust-best-practices`, `rust-review` and `rust-port` skills) for the guest
   agents, from a clone pinned to one commit in `~/.local/share/claude-marketplaces/`;
9. before the server is installed, while `/opt/sherpa` does not exist, deletes the first-boot
   `sherpa` account (uid 1000) that a guest built by an older Sherpa has, with its home and its
   line in `/etc/sudoers.d/90-cloud-init-users`, checking the changed file with `visudo` before it
   replaces the old one. It never touches an installed server;
10. installs a Sherpa server with the checkout's `scripts/sherpa_install.sh`, which creates the
   `sherpa` service account and adds the login to the `sherpa` group;
11. on every run, checks that `sherpa` is that service account: a system uid, shell `nologin`,
   not in `sudo`, no sudoers rule, no `authorized_keys`, and the owner of `/opt/sherpa`. If not,
   it stops and says what is wrong; it does not fix it;
12. adds the login to the `docker`, `libvirt` and `kvm` groups, from its next session on;
13. initializes the server unattended: it generates the `sherpa-admin` password, a `dev` user (an
   administrator) with its own password, and an SSH key `~/.ssh/id_ed25519` for it, kept in
   `~/.env.d/sherpa-account.env` (mode `600`). It runs `sherpad init` as `sherpa` with them,
   giving it a copy of the public key outside the login's home, which `sherpa` cannot read, and
   starts `sherpad`;
14. copies the server's certificate from `/opt/sherpa/.certs` (readable only by `sherpa`) to
   `~/.sherpa/config/server.crt`, points the guest's `sherpa` CLI at its own server, trusting
   that copy, and logs in as `dev`;
15. creates a `dev` OS account with the same SSH key and trusts the guest's own host key. The SSH
   config Sherpa writes for each lab reaches its nodes through the server as the Sherpa user
   (`ProxyJump dev@<server>`), so lab tests and SSH provisioners need both, as on any Sherpa
   server.

Nothing is prompted for. Login shells load `~/.env.d/`, so `sherpa login` works there without
prompts too. Node images are not part of provisioning; [seed them](#seeding-images) afterwards.

## Controller node

`ctl01` is where the agent bus and everything the host used to run for it live: the bus
container, the host's `agent-bus` commands and their record, the host agent (Claude Code) that
sends tasks, and the `agent-bus:agent` task that starts the dev servers' guest agents over SSH.
It runs no `sherpad`, has no libvirt and no seeded images, and keeps no secret on disk: every
secret comes from pass-cli, logged in with a personal access token, into the one command that
needs it (see [Secrets on ctl01](#secrets-on-ctl01)).

In the `controller` role, `provision/setup.sh`:

1. stops before any change when the login is `sherpa` or `dev`, as on a dev server, or when
   `GIT_USER_NAME` or `GIT_USER_EMAIL` from `provision/ctl01-git.env` is unset, empty or still
   the example's placeholder (see [Commit identity on ctl01](#commit-identity-on-ctl01));
2. checks that the provisioner copied the controller key to `~/.ssh/id_ed25519`, and adds a
   `Host dev*` block with `StrictHostKeyChecking accept-new` to `~/.ssh/config`, so `ctl01`
   trusts a dev server's host key from its first connection (see
   [Controller SSH key](#controller-ssh-key));
3. installs `build-essential`, `pkg-config`, `clang`, `cmake`, `git`, `jq`, `rsync`, `curl` and
   Ubuntu's Docker (`docker.io`) with apt;
4. installs mise and the tools in `provision/ctl01-mise.toml`, which the provisioner copies to
   `~/.config/mise/config.toml`: Rust stable, `gh`, `shellcheck`, Claude Code and the `nats` CLI;
5. sets `git config --global user.name` and `user.email` from `GIT_USER_NAME` and
   `GIT_USER_EMAIL`, and points git at `gh auth git-credential`, which authenticates with
   whatever `GH_TOKEN` pass-cli gives the command. No GitHub token is on `ctl01`'s disk;
6. clones `bwks/sherpa` into `~/code/rust/sherpa`, or only fetches when it exists, sets
   `core.hooksPath` to `.githooks` and installs `rusty-lints` from the checkout's `mise.toml`, the
   pre-commit hook's one tool;
7. installs [pass-cli](https://protonpass.github.io/pass-cli/) into `~/.local/bin` with Proton's
   installer, once;
8. builds `agent-bus`, with the record, from the checkout as it is and installs it as
   `~/.local/bin/agent-bus`. Running it again builds the checkout's current state: pull it, then
   `sherpa provision -n ctl01`, or build and install by hand;
9. sets Claude Code's attribution as on the dev servers, and marks its onboarding done, so it
   starts with the token from pass-cli and no login (see [Claude Code on ctl01](#claude-code-on-ctl01));
10. adds the login to the `docker` group, from its next session on.

The provisioner also copies `provision/ctl01-sherpa.env` and `provision/ctl01-claude.env` to
`~/.config/mise/`. They hold pass-cli references (`pass://<vault>/<item>/<field>`), not secrets.

### Commit identity on ctl01

Commits on `ctl01` are the user's, so the user's name and email are in a file of their own, not
in the repository: `provision/ctl01-git.env`, which git ignores. Make it on the host before the
first `up`, from the example beside it:

```
cp <repo>/tests/environments/dev/provision/ctl01-git.env.example <repo>/tests/environments/dev/provision/ctl01-git.env
```

and set its two variables:

| Variable | Sets |
|---|---|
| `GIT_USER_NAME` | `git config --global user.name` |
| `GIT_USER_EMAIL` | `git config --global user.email` |

The manifest names it as one of `ctl01`'s env files, so the CLI copies it to `~/.env.d/` on
`ctl01` and provisioning reads it from there. [`lab.sh`](lab.sh) refuses `up`, `redeploy` and
`provision` while it is missing, and provisioning stops before any change while either variable
is empty or still the example's placeholder. Edit the file and run `sherpa provision -n ctl01`
through `lab.sh` to change the identity.

### Controller SSH key

`ctl01` logs in to the dev servers with its own key, `ctl01_ed25519`, kept in the lab directory
on the host beside the manifest. [`lab.sh`](lab.sh) makes it with
`ssh-keygen -t ed25519 -N "" -C ctl01@sherpa-dev` when it is missing, before it runs the
`sherpa` command, so `sherpa up` never fails on a missing key. The manifest copies the private
half to `ctl01` only, as `~/.ssh/id_ed25519` (mode `600`), and the public half to every node;
each dev server adds it to its login's `authorized_keys`. The key outlives the lab, so a rebuilt
node of either kind trusts the other again without a step by hand. Delete it from the lab
directory, and bring the lab up again, to replace it.

`ctl01` reaches the dev servers by name: the lab's DNS answers `dev01` and `dev02`. A dev
server's host key is accepted on `ctl01`'s first connection to it; after a dev server is
rebuilt, its new key is refused until the old one is removed, on `ctl01`:

```
ssh-keygen -R dev01
```

### Secrets on ctl01

pass-cli on `ctl01` is logged in with a personal access token that can read only the items the
bus needs:

| Vault | Item | Fields |
|---|---|---|
| `sherpa` | `github` | `GH_TOKEN`, `GH_TOKEN_RO`, `GH_HOST` |
| `sherpa` | `agent-bus` | `AGENT_BUS_HOST_SEED` |
| `API` | `claude` | `CLAUDE_CODE_OAUTH_TOKEN` |

Make the token on the host, give it those items, and check what it can read:

```
pass-cli personal-access-token create --name sherpa-ctl01 --expiration 3m --output human
pass-cli personal-access-token access grant --personal-access-token-name sherpa-ctl01 --vault-name sherpa --item-title github
pass-cli personal-access-token access grant --personal-access-token-name sherpa-ctl01 --vault-name sherpa --item-title agent-bus
pass-cli personal-access-token access grant --personal-access-token-name sherpa-ctl01 --vault-name API --item-title claude
pass-cli personal-access-token access list-access --personal-access-token-name sherpa-ctl01 --output human
```

Then log in on `ctl01`, typing the token at the silent prompt so it is in no history or command
line, and check that the GitHub token resolves:

```
read -rs PAT && pass-cli login --pat "$PAT"; unset PAT
pass-cli run --env-file ~/.config/mise/sherpa.env -- gh auth status
```

The token lasts three months. Renew it on the host before it expires:

```
pass-cli personal-access-token renew --personal-access-token-name sherpa-ctl01 --expiration 3m
```

A rebuilt `ctl01` needs the login again.

### Claude Code on ctl01

Nobody logs in to Claude Code on `ctl01`. Start it with the mise task, in the checkout:

```
cd ~/code/rust/sherpa
mise run claude
```

The task runs `claude` under two `pass-cli run --no-masking` commands, one with
`~/.config/mise/claude.env` and one with `~/.config/mise/sherpa.env`, without pass-cli's masking
of secrets in the output, so Claude Code keeps the terminal. pass-cli resolves
`CLAUDE_CODE_OAUTH_TOKEN` from `API/claude`, and `GH_TOKEN`, `GH_TOKEN_RO` and `GH_HOST` from
`sherpa/github`, into the environment of that one Claude Code process; none of them is written
to disk, a profile or a login shell's environment. Arguments after `--` go to `claude`, such as
`mise run claude -- --resume`.

The session has the GitHub write token as `GH_TOKEN`, so `gh` works in it (`gh auth status`),
and git pushes through `gh auth git-credential`: Claude Code on `ctl01` does the host's GitHub
work, such as merges, branch deletes and releases. Its commits carry the identity from
`provision/ctl01-git.env` (see [Commit identity on ctl01](#commit-identity-on-ctl01)). It gets
no bus seed: the task drops `AGENT_BUS_HOST_SEED`, and the `agent-bus:*` tasks load it
themselves.

### Tasks on ctl01

`provision/ctl01-mise.toml` defines the bus's tasks. Each that needs a secret runs its one
command under `pass-cli run`, and those that act as the host set
`AGENT_BUS_SEED="$AGENT_BUS_HOST_SEED"` and drop the store's other names first:

| Task | Runs |
|---|---|
| `agent-bus:start` | `agent-bus bus start --listen <ctl01's management address> --agents ~/.config/agent-bus/agents.toml` |
| `agent-bus:stop` | `agent-bus bus stop` |
| `agent-bus:agent <node> [agent]` | `dev/agent-bus/start-agent.sh` from the checkout, with the Claude token, the GitHub write token and the host's seed |
| `agent-bus:host -- <args>` | any `agent-bus` command as the host, with the GitHub write token: `send`, `listen host`, `agents`, `show` |
| `claude` | Claude Code with the Claude token and the GitHub tokens, see [above](#claude-code-on-ctl01) |

## Secrets

These are the dev servers' provisioning secrets; `ctl01` gets none (see
[Secrets on ctl01](#secrets-on-ctl01)). The manifest names env files for each dev server. Each `${NAME}` in a value is filled in by the CLI from
your environment when it provisions, so no secret is in the repository, on a command line or sent
to the Sherpa server. They land in `~/.env.d/` in the guest, mode `600`. `sherpa up` stops before
it changes the node if a variable they name is not set.

- `provision/github.env`: `GH_TOKEN=${GH_TOKEN_RO}`, the read-only GitHub token, for git and `gh`.
  It is the only GitHub token on the guest's disk. It can read issues, pull requests, checks and
  CI logs, and clone and fetch; GitHub refuses it a push or any other write.

  Make it a fine-grained personal access token for the account the guests commit as, with access
  to `bwks/sherpa` and `bwks/sherpa-docs` and these repository permissions, all read-only:
  Contents, Issues, Pull requests, Actions, Commit statuses and Metadata. Store it in the secret
  store as `GH_TOKEN_RO`.

  The write token, `GH_TOKEN` in the secret store, never goes to the guest's disk. `ctl01` sends
  it to the guest agent each time `agent-bus:agent` starts it, and the agent uses it only for
  `--github` tasks and, after their runs, to update the pull requests' Generation section (see "GitHub tokens" in the
  [agent bus document](../../../docs/architecture/AGENT_BUS.md#github-tokens)). Pushing from a
  shell in the guest therefore fails: commit there, and push from a `--github` task.
- `provision/sccache.env`: `RUSTC_WRAPPER=sccache`, and `SCCACHE_REDIS_ENDPOINT` and
  `SCCACHE_REDIS_PASSWORD` from your environment. Rust builds in the guest keep their compiled
  crates in the host's build cache, the Redis server that
  `uv run tests/harness/test_env.py cache start` runs (see
  [build cache](../../README.md#build-cache)). The endpoint is
  `redis://<Sherpa server address>:6379`, with the address from the host's CLI configuration;
  the password is in `~/.local/state/sherpa-tests/build-cache/` on the host.

On its own, sccache refuses to start when it cannot reach Redis, and every compilation then
fails. `provision/sccache.env` therefore also sets `SCCACHE_MULTILEVEL_CHAIN=redis` and
`SCCACHE_MULTILEVEL_WRITE_ERROR_POLICY=ignore`. As a one-level multi-level cache, Redis is
best-effort: when it refuses connections (the cache is stopped), sccache starts anyway and
compiles locally, but each cacheable crate waits about 20 seconds for Redis first, about 10 on
the lookup and 10 on the store. A build of the workspace is then much slower than one without
the cache. When the host does not answer at all, the server's check of Redis outlasts the
client's 10 second wait for the server and the build still fails. In either case, start the
cache on the host, or build without it in the guest with `RUSTC_WRAPPER= cargo ...`.

Put the variables in the environment with a `mise` task that loads them from the secret store,
rather than typing them.

## Bringing the lab up

On the host, bring the lab up from a lab directory outside the repository, linking the manifest
and the provisioning from the host's checkout (`<repo>` below):

```
mkdir -p ~/labs/sherpa-dev
cd ~/labs/sherpa-dev
ln -s <repo>/tests/environments/dev/manifest.toml manifest.toml
ln -s <repo>/tests/environments/dev/provision provision
sherpa server user device-password
cp <repo>/tests/environments/dev/provision/ctl01-git.env.example <repo>/tests/environments/dev/provision/ctl01-git.env
<repo>/tests/environments/dev/lab.sh ~/labs/sherpa-dev up
```

Fill in `provision/ctl01-git.env` before `up` (see
[Commit identity on ctl01](#commit-identity-on-ctl01)).

[`lab.sh`](lab.sh) makes `ctl01`'s SSH key in the lab directory when it is missing (see
[Controller SSH key](#controller-ssh-key)), refuses `up`, `redeploy` and `provision` while
`provision/ctl01-git.env` is missing, then runs the `sherpa` command it is given in the lab
directory. Run `sherpa redeploy` and `sherpa provision` through it too, as they copy the key; a
host task that brings the lab up calls it.

`sherpa up` is refused until the lab owner has set a device password, the password of their login
on the node. `sherpa server user device-password` asks for the Sherpa login password, then the
device password twice; set it once, not for each lab. Run `sherpa up` with the variables from
[Secrets](#secrets) in its environment. It builds and provisions all three nodes. A manifest cannot
point at another directory's provisioning and still be brought up elsewhere: the CLI resolves
relative paths from the directory `sherpa up` runs in, so the links are what every layout
shares.

`sherpa up` prints nothing until it finishes when run through a `mise` task, because the task's
output is buffered. Do not stop it: an interrupted `up` leaves a half-created lab that must be
destroyed first. It writes `.sherpa/lab-info.toml`, `.sherpa/ssh/config` and
`.sherpa/ssh/known_hosts` into the lab directory, and no key for you: the nodes take your own.
Then log pass-cli in on `ctl01` (see [Secrets on ctl01](#secrets-on-ctl01)).

## Connecting

The guests are rebuilt from the manifest, so their addresses change with every `sherpa up`: never
write it down or hard-code it anywhere, and derive it from the files Sherpa generates for the lab.

`.sherpa/ssh/config` routes through a ProxyJump to the host's Sherpa server. Its alias is
`<node>.<lab id>`, with `id` from `.sherpa/lab-info.toml`:

```
cd ~/labs/sherpa-dev
ssh -F .sherpa/ssh/config dev01.<lab id>
```

For a faster connection, after every `sherpa up` or `sherpa redeploy` write a direct config
from it:

```
uv run <repo>/tests/environments/dev/direct_ssh_config.py ~/labs/sherpa-dev
ssh -F ~/labs/sherpa-dev/.sherpa/ssh/direct_config dev01
ssh -F ~/labs/sherpa-dev/.sherpa/ssh/direct_config dev02
ssh -F ~/labs/sherpa-dev/.sherpa/ssh/direct_config ctl01
```

`direct_ssh_config.py` resolves every node from the lab's `.sherpa/ssh/config` and
`.sherpa/lab-info.toml`, and writes `.sherpa/ssh/direct_config` with no ProxyJump, the bare node
name as its alias, and a shared master connection, so each command after the first takes
milliseconds. The master socket lives in `$XDG_RUNTIME_DIR`. `sherpa destroy` deletes the file
with `.sherpa/`. Close a node's master connection with `ssh -F .sherpa/ssh/direct_config -O exit dev01`.

The node logs in as you, with your own key: Sherpa's config names no key file for it, and
neither does the direct config, so `ssh` uses your SSH agent or your default key files, as it
already does for the ProxyJump hop. `ssh -F` does not read `~/.ssh/config`.

Do not add SSH config to `~/.ssh` or mount the guest on the host; use the generated config.

## Seeding images

Node images are not copied while the lab is built. Once provisioning has finished, copy the
host's VM images into each dev server (not `ctl01`, which has no Sherpa server), on the host:

```
<repo>/tests/environments/dev/seed-images.sh ~/labs/sherpa-dev dev01
<repo>/tests/environments/dev/seed-images.sh ~/labs/sherpa-dev dev02
```

For each model and version in [`images.toml`](images.toml), the script asks the guest's server
whether it has the image and skips it if so. Otherwise it copies the entry's `source` under
`/opt/sherpa/images` from the host with rsync over the lab's `.sherpa/ssh/config` into
`/var/tmp/sherpa-seed/` in the guest, imports it with the guest's `sherpa server image import`,
and deletes the staged copy. An interrupted copy resumes on the
next run, and running it again only imports what is missing. An image the host does not have or
that fails to import is reported, the rest go on, and the script exits with status 1. The
guest's CLI is already logged in, so no password is needed. The first version imported for a
model becomes its default, so `images.toml` lists the default first.

`images.toml` names one version of every VM model the host has, including `flatcar_sandbox`,
the base image sandboxes boot, about 117 GiB in all, of which `cisco_ise` is 23 GiB. With the
toolchains and checkouts that fills about half of a guest's 300 GiB disk. An import briefly needs the image twice, the staged copy and the imported one.
Unikernel images (`nanos_unikernel`, `unikraft_unikernel`) are not seeded: their folders hold
`disk.qcow2` or `kernel.elf`, not a `virtioa.qcow2`.

The network-OS and Windows images are seeded for image and config work only. Never boot them in
a dev server: a dev server is a VM, so they run nested there and take many minutes to boot. Test
generic paths on Alpine, Ubuntu and containers. Windows checks are run by the host on its own
Windows box ([dev-windows](../dev-windows/README.md)).

Some images need a file that an import does not bring: vEOS boots from the Aboot ISO,
`/opt/sherpa/images/arista_eos/virtual_machine/aboot_iso/aboot.iso` in the guest, and without it `sherpa up`
fails for a VM `arista_eos` node. Each `[[images]]` entry in `images.toml` has a `model`, a
`version` and a `source`, the disk's path under `/opt/sherpa/images` on the host. The source is
its own key because the host runs a released Sherpa whose folder names can differ from the
guest's model names. The sources follow the host's `<model>/<kind>/<version>/` folders; when an
update renames the host's folders, update the sources.
`images.toml` lists the extra files under `[[extra_files]]`, each a `path` under
`/opt/sherpa/images` in the guest and a `source` under `/opt/sherpa/images` on the host. After
the images, the script compares each file's SHA-256 on the host and in the guest and skips it
when they match. Otherwise it copies the file through the same staging folder, checks the
copy's SHA-256, and installs it at its `path` in the guest, owned by the guest's `sherpa`
account and group `kvm`, mode `640`. Each of its folders that is missing is created owned by
`sherpa:sherpa` and mode `775`; folders that exist are left as they are. The file's owner and
both modes are the ones `sherpad doctor --images` sets.
Files are reported and counted like the images: missing on the host, a failed copy or a checksum mismatch is a failure.

Container images are not seeded: the host's `/opt/sherpa/images` holds no container image to
copy, and `sherpa server image import` takes a container image only as a `docker save` archive.
Pull the ones a test needs in the guest, for example
`sherpa server image pull --model frr_linux --version 10.5.2`. Images that are not in a public
registry, such as `arista_eos` and `juniper_evolved` containers, need their vendor's archive
copied into the guest and imported with `sherpa server image import --model <model> --kind
container --version <version> --src <archive>`.

## Developing

Everything runs in the guest, as its login (see [Login account](#login-account)), which has
passwordless `sudo`. The tools from mise are on the `PATH` of login shells, so run commands
through one: `ssh -F .sherpa/ssh/direct_config dev01 'bash -lc "cargo --version"'`.

- **Code:** the checkouts are `~/code/rust/sherpa` and `~/code/rust/sherpa-docs`. They are the
  only working copies: commit and push from there. Git authenticates through `gh` with
  `GH_TOKEN`, which is read-only in a login shell; a push needs the write token (see
  [Secrets](#secrets)).
- **Build and install:** install a debug build. `dev/rebuild` builds the eBPF program, the
  Tailwind CSS and the workspace in debug mode, installs `sherpad` and `sherpa` in
  `/opt/sherpa/bin` and restarts `sherpad`:
  ```
  cd ~/code/rust/sherpa
  dev/rebuild
  ```
  A release build takes 6–7 minutes against a debug build's incremental seconds, and no live
  test on the dev server needs one: do not build `--release` to install. The VM code suite
  builds its own release archives, and `scripts/sherpa_update.sh` installs published ones.
- **Rebuilt artifacts:** `dev/rebuild` rewrites two committed files,
  `crates/ebpf-redirect/ebpf-redirect.elf` and `crates/server/web/static/css/tailwind.css`.
  Do not commit them from a rebuild: put them back with
  `git restore crates/ebpf-redirect/ebpf-redirect.elf crates/server/web/static/css/tailwind.css`.
  Commit them only with a change to the eBPF program, or to the templates' Tailwind classes.
- **Update to a release:** `sudo bash ~/code/rust/sherpa/scripts/sherpa_update.sh --version vX.Y.Z`.
- **Tests:** formatting, clippy, unit and database tests, integration tests and the lab tests all
  run in the guest, as described in [running tests](../../README.md). The guest's `sherpa` CLI
  is already logged in as `dev`.
- **Pre-commit hook:** provisioning enables it in `~/code/rust/sherpa` (step 6). It runs
  `rusty-lints` and the `dev/check-*.sh` scripts, which refuse lint exceptions, code in a
  `mod.rs`, code blocks in doc comments, issue and pull request numbers in comments, and web UI template tags that decide from an enum's text; CI runs the
  same checks. The list is in the [main README](../../../README.md#code-quality).

Nested lab VMs run slower in the guest than on the host, so run the final check on the host
before a release.

## Guest agents

Each dev server runs one guest agent, named as its node: `dev01` on `dev01` and `dev02` on
`dev02`. With the bus running, start or restart one on `ctl01` with the `agent-bus:agent` task
(see [Tasks on ctl01](#tasks-on-ctl01) and "Operating it" in the
[agent bus document](../../../docs/architecture/AGENT_BUS.md#operating-it)), giving the node; the
agent's name, an optional second argument, defaults to the node's:

```
mise run agent-bus:agent dev01
mise run agent-bus:agent dev02
```

The task runs `dev/agent-bus/start-agent.sh` from `ctl01`'s checkout. It reaches the node over
SSH by its name, with `ctl01`'s key (see [Controller SSH key](#controller-ssh-key)), enrolls the
agent with a fresh key, refusing any previous one, and pipes the key, the Claude token, the
GitHub write token and the bus's CA certificate into `dev/agent-bus/start-guest.sh` in the guest,
with `AGENT_BUS_URL` set to the URL in `ctl01`'s `bus.toml`. The script pipes the key and both
tokens on to the agent's stdin: the agent holds them in memory, never in its environment. No key
is made or stored by hand, and neither agent is listed in the agents file. The agent is built
from the guest's own checkout, so a change to the agent or to `start-guest.sh` reaches a guest
when its checkout is pulled and its agent started again; a change to `start-agent.sh` reaches
`ctl01` when its checkout is pulled. The agent's log is `~/agent-bus-<agent>.log` in the guest.
To retire one, stop its agent and run `mise run agent-bus:host -- unenroll <agent>` on `ctl01`,
which also deletes its inbox. Starting a node under a new name stops the agent of its old name,
as one agent runs per checkout; the steps for a rename, and what happens to the old name's
history, are under "Renaming a guest agent" in the
[agent bus document](../../../docs/architecture/AGENT_BUS.md#operating-it).

### Reaching the bus

The bus runs on `ctl01` and listens on one address: `ctl01`'s management address, which
`agent-bus:start` passes as `--listen`. All three nodes are on the lab's management network, so
both agents reach the bus there directly, and the host takes no part. The address changes only
when `ctl01` is created again, by `sherpa up` or `sherpa redeploy -n ctl01`; then run
`agent-bus:start`, which issues a server certificate for the new address, and start both agents
again. Redeploying a dev server leaves the address as it is.

Each dev server has its own lab management ranges, in its `provision/<node>.env`, which the setup
script passes to `sherpad init`:

| Server | IPv4 | IPv6 |
|---|---|---|
| dev01 | `172.28.0.0/16` | `fd00:b0d1::/48` |
| dev02 | `172.29.0.0/16` | `fd00:b0d2::/48` |

They are apart from the host's defaults, `172.31.0.0/16` and `fd00:b00b::/48`, and from each
other. A lab inside a dev server with the defaults could be given the same subnet as
`sherpa-dev` on the host, putting the bus address on a bridge inside that dev server; its agent
would then reach its own bridge, get "connection refused" and stop. Separate ranges per server
also let a tailnet auto-approve each server's lab routes without overlap. `init` writes the
prefixes only with a new config, so the setup script fails when an existing config has others:
destroy that server's labs, set `management_prefix_ipv4` and `management_prefix_ipv6` in
`/opt/sherpa/config/sherpa.toml`, and restart `sherpad`.

## Moving the bus from the host

A bus running on the host moves to `ctl01` with its keys, its record and its stored messages,
once `ctl01` is provisioned and pass-cli is logged in there. Let running tasks finish first. On the host, in the
lab directory, with `ctl01` in the direct config:

```
agent-bus bus stop
ssh -F .sherpa/ssh/direct_config ctl01 'mkdir -p -m 700 ~/.local/state/agent-bus ~/.config/agent-bus'
tar -C ~/.local/state/agent-bus -cf - tls enrolled.toml host-import.toml agent-bus.db* | ssh -F .sherpa/ssh/direct_config ctl01 'tar -C ~/.local/state/agent-bus -xpf -'
tar -C ~/.config/agent-bus -cf - agents.toml | ssh -F .sherpa/ssh/direct_config ctl01 'tar -C ~/.config/agent-bus -xpf -'
docker run --rm -v sherpa-agent-bus-data:/data:ro alpine tar -C /data -cf - . | ssh -F .sherpa/ssh/direct_config ctl01 'docker run --rm -i -v sherpa-agent-bus-data:/data alpine tar -C /data -xpf -'
```

`tar -p` keeps each file's mode: the CA key, the registry and the record stay readable only by the
login. The last line copies the bus's stored messages, the Docker volume `sherpa-agent-bus-data`,
into a volume of the same name on `ctl01`. It is needed: the record keys each message by its
stream sequence and skips a sequence it already holds, so a record moved without its stream would
silently drop new messages until the new stream's sequence passed the old one's. Then, on
`ctl01`:

```
cd ~/code/rust/sherpa
mise run agent-bus:start
mise run agent-bus:agent dev01
mise run agent-bus:agent dev02
```

`bus start` reuses the CA and issues a server certificate for `ctl01`'s address, and starting
the agents gives them the new URL. Run the host agent on `ctl01` from then on, and set
`AGENT_BUS_HOST_PROJECT` there to Claude Code's project folder of `ctl01`'s checkout (see "The
host's usage" in the [agent bus document](../../../docs/architecture/AGENT_BUS.md#operating-it)).
The host's copies of the files and the volume are not used by the bus on `ctl01`.

## Tearing down

`sherpa destroy` takes all three nodes down: push any work from the guests first, since
destroying the lab deletes their checkouts, and copy the bus off `ctl01` if you mean to keep it
(see [Rebuilding](#rebuilding)). Then, in the lab directory:

```
ssh -F .sherpa/ssh/direct_config -O exit dev01
ssh -F .sherpa/ssh/direct_config -O exit dev02
ssh -F .sherpa/ssh/direct_config -O exit ctl01
sherpa destroy
```

To rebuild one node and leave the others running, use `sherpa redeploy -n <node>` instead (see
[Rebuilding](#rebuilding)).

## Rebuilding

A guest built before the login moved off `sherpa` cannot be converted: the login is recorded
for the node only by `sherpa up` and `sherpa redeploy`, which both make a new disk, and setup
refuses to run there (`sherpa provision` stops at step 1).

Rebuild one node with `lab.sh ~/labs/sherpa-dev redeploy -n dev02` (or `dev01`, or `ctl01`): it
destroys that node and recreates it with a new disk, runs its provisioners again, and leaves the
other nodes and the lab as they are, so the other guests keep working. `sherpa destroy` and
`sherpa up` rebuild all three.

Rebuilding a node deletes its disk. Copy out first what is worth keeping:

- unpushed commits and uncommitted work in its checkouts: push them, or copy patches out;
- the agent's `~/.claude` (memory and session history): the guest agent's on a dev server, the
  host agent's on `ctl01`. Claude Code names its project folders from the checkout's path, so the
  memory goes back under `~/.claude/projects/-home-<login>-code-rust-sherpa` in the new guest;
- on a dev server, `~/.env.d/`: the files setup and the provisioner write there are made again,
  so only copy anything added by hand. Do not copy `sherpa-account.env` back: setup makes new
  passwords for the new server;
- on `ctl01`, the bus: its state directory, its agents file and its volume, copied off and back
  as in [Moving the bus from the host](#moving-the-bus-from-the-host), with `ctl01` in place of
  the host. Without them the new `ctl01` starts a new bus with a new CA, an empty registry and an
  empty record, and needs the agents file written again with the host's public key;
- scratch work in the home directory.

Then redeploy the node, or bring the lab up as in [Bringing the lab up](#bringing-the-lab-up),
write the direct config again, and finish the node:

- a dev server: [seed its images](#seeding-images), run `ssh-keygen -R <node>` on `ctl01` (see
  [Controller SSH key](#controller-ssh-key)) and start its guest agent from `ctl01`;
- `ctl01`: log pass-cli in (see [Secrets on ctl01](#secrets-on-ctl01)), put the bus's files and
  volume back, run `agent-bus:start` and start both guest agents again (see
  [Reaching the bus](#reaching-the-bus)).

## Another dev server

This host has no cores left for a third dev server of this size: each NUMA node holds one, and
the host keeps one core per node. A third means smaller servers, sharing cores on purpose, or
another host; decide that first. A third is another `[[nodes]]` entry in `manifest.toml`, a
copy of one of the two with its own name and its own CPU, NUMA and disk I/O pinning (`cpu`,
`numa`, `boot_disk`), and its memory should fit on the NUMA node it prefers. Its name must start
with `dev`, as `ctl01`'s SSH config accepts new host keys only for `dev*`, and it copies
`ctl01_ed25519.pub` as the other two do. Its agent takes the node's name.
