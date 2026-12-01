#!/usr/bin/env bash
# Enroll a dev server's guest agent on the bus and start it, from the controller node (ctl01),
# where the bus runs. The agent's name is <agent>, or the node's when none is given. The
# `agent-bus:agent` mise task on the controller runs it from the controller's checkout, with
# agent-bus built from that checkout on the PATH.
#
#   start-agent.sh <node> [agent]
#
# Starting a node under a new agent name stops the agent of its old name: start-guest.sh runs one
# agent per checkout. Retire the old name with `agent-bus unenroll <old name>`, with the host's
# seed in AGENT_BUS_SEED so its inbox is deleted too.
#
# It needs, in its environment, CLAUDE_CODE_OAUTH_TOKEN (from `claude setup-token`) and
# AGENT_BUS_SEED, the host's seed; the mise task loads both from the secret store. GH_TOKEN, the
# GitHub token that can write, is optional: without it the agent runs, and its --github tasks
# fail. Optional too: AGENT_BUS_MODEL, the guest's default model, passed on to start-guest.sh, and
# AGENT_BUS_BIN, the agent-bus binary to use (default: `agent-bus` on PATH).
#
# It reaches the node over SSH by its name, which the lab DNS answers, with the controller's own
# key and SSH config, and finds the bus's URL in the bus record that `agent-bus bus start` wrote.
# It then runs `agent-bus enroll <agent>`, which gives the agent a fresh key and refuses its
# previous one, and pipes the Claude token, the GitHub write token, the new seed and the bus's CA
# certificate over SSH stdin into dev/agent-bus/start-guest.sh in the guest. The seed only
# travels through that pipe: it is never in a variable, a command line, a file or a log. All three
# secrets travel only through that pipe, and start-guest.sh pipes them on to the agent's stdin:
# the guest agent holds them in memory, never in its environment. It gives the Claude token to
# each Claude Code run and the GitHub write token to --github tasks alone; the only GitHub token
# on the guest's disk is the read-only one, from provisioning. The CA certificate (not secret) is
# the one `agent-bus bus start` made, tls/ca.pem in the state directory; the guest agent trusts
# only it.
set -euo pipefail

if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    echo "Usage: $0 <node> [agent]" >&2
    exit 2
fi
NODE="$1"
AGENT="${2:-${NODE}}"
# Where the checkout is in the guest, relative to the home directory SSH starts in;
# provisioning clones it there.
GUEST_REPO="code/rust/sherpa"

# The node name is the SSH destination; the agent name goes into the remote command. Hold both to
# the agent name rule.
if ! [[ "${NODE}" =~ ^[a-z0-9-]{1,32}$ ]]; then
    echo "Node '${NODE}' is not a valid node name: 1 to 32 lowercase letters, digits and hyphens" >&2
    exit 2
fi
if ! [[ "${AGENT}" =~ ^[a-z0-9-]{1,32}$ ]]; then
    echo "Agent '${AGENT}' is not a valid agent name: 1 to 32 lowercase letters, digits and hyphens" >&2
    exit 2
fi
if [ -z "${CLAUDE_CODE_OAUTH_TOKEN:-}" ] || [ -z "${AGENT_BUS_SEED:-}" ]; then
    echo "Set CLAUDE_CODE_OAUTH_TOKEN and AGENT_BUS_SEED (the host's seed) in the environment" >&2
    exit 2
fi
# The token is never printed, not even in an error.
if [ -z "${GH_TOKEN:-}" ]; then
    echo "GH_TOKEN is not set: the agent starts without a GitHub write token, and its --github tasks fail" >&2
elif ! [[ "${GH_TOKEN}" =~ ^(github_pat_|gh[pousr]_)[A-Za-z0-9_]+$ ]]; then
    echo "GH_TOKEN is not a GitHub token (github_pat_..., ghp_...)" >&2
    exit 2
fi

case "${XDG_STATE_HOME:-}" in
    /*) STATE_HOME="${XDG_STATE_HOME}" ;;
    *) STATE_HOME="${HOME}/.local/state" ;;
esac
BUS_RECORD="${STATE_HOME}/agent-bus/bus.toml"
BUS_CA="${STATE_HOME}/agent-bus/tls/ca.pem"
for file in "${BUS_RECORD}" "${BUS_CA}"; do
    if [ ! -f "${file}" ]; then
        echo "${file} not found: start the bus with \`agent-bus bus start\` first" >&2
        exit 1
    fi
done

# The first top-level `key = "value"` string in a TOML file.
toml_string() {
    sed -n "s/^$1[[:space:]]*=[[:space:]]*\"\([^\"]*\)\".*/\1/p" "$2" | head -n 1
}

URL="$(toml_string url "${BUS_RECORD}")"
if ! [[ "${URL}" =~ ^nats://[0-9.]+:[0-9]+$ ]]; then
    echo "The bus URL in ${BUS_RECORD} is not nats://<ipv4>:<port>" >&2
    exit 1
fi

MODEL_ENV=""
if [ -n "${AGENT_BUS_MODEL:-}" ]; then
    if ! [[ "${AGENT_BUS_MODEL}" =~ ^[a-z0-9.-]+$ ]]; then
        echo "AGENT_BUS_MODEL '${AGENT_BUS_MODEL}' is not a model alias or ID" >&2
        exit 2
    fi
    MODEL_ENV="AGENT_BUS_MODEL=${AGENT_BUS_MODEL} "
fi
REMOTE="AGENT_BUS_URL=${URL} ${MODEL_ENV}bash -lc '${GUEST_REPO}/dev/agent-bus/start-guest.sh ${AGENT}'"

AGENT_BUS="$(command -v "${AGENT_BUS_BIN:-agent-bus}" || true)"
if [ -z "${AGENT_BUS}" ] || [ ! -f "${AGENT_BUS}" ] || [ ! -x "${AGENT_BUS}" ]; then
    echo "agent-bus binary '${AGENT_BUS_BIN:-agent-bus}' not found or not executable: install it to ~/.local/bin or set AGENT_BUS_BIN" >&2
    exit 1
fi

# ssh never gets the secrets in its environment.
SECRETS=(-u AGENT_BUS_SEED -u CLAUDE_CODE_OAUTH_TOKEN -u GH_TOKEN -u GH_TOKEN_RO -u GITHUB_TOKEN)
node_ssh() {
    env "${SECRETS[@]}" ssh "${NODE}" "$@"
}

# Reach the guest before enrolling: enrolling refuses the agent's previous key at once.
if ! node_ssh true < /dev/null; then
    echo "Unable to reach ${NODE} over SSH; nothing was enrolled" >&2
    exit 1
fi

echo "Enrolling '${AGENT}' on ${URL} and starting it on ${NODE}" >&2
# On the guest script's stdin: the Claude token, the GitHub write token (an empty line when there
# is none), then the seed straight from enroll, each on a line, then the CA certificate to the
# end. printf is a shell builtin, so neither token is ever a process's command line. If enroll
# fails, the guest script gets no seed and exits without touching the running agent.
{
    printf '%s\n' "${CLAUDE_CODE_OAUTH_TOKEN}"
    printf '%s\n' "${GH_TOKEN:-}"
    env -u GH_TOKEN -u GH_TOKEN_RO -u GITHUB_TOKEN "${AGENT_BUS}" enroll "${AGENT}" || exit 1
    cat "${BUS_CA}"
} | node_ssh "${REMOTE}"
