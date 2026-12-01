#!/usr/bin/env bash
# Runs a `sherpa` command for the dev lab, in its lab directory on the host, after making the
# controller node's SSH key there when it is missing. The manifest copies the key's private half
# to ctl01 and its public half to every dev server, so `sherpa up`, `redeploy` and `provision`
# need it; making it here means none of them fails on a missing key. The key is kept across
# rebuilds, so the servers keep trusting a rebuilt ctl01 and the other way round. Before `up`,
# `redeploy` and `provision`, it also checks for provision/ctl01-git.env, ctl01's commit identity,
# which the user fills from provision/ctl01-git.env.example and which is not in the repository.
#
#   tests/environments/dev/lab.sh <lab dir> <sherpa command> [args...]
#   tests/environments/dev/lab.sh ~/labs/sherpa-dev up
#
# The lab directory holds the links to this directory's manifest.toml and provision/, as
# README.md shows.
set -euo pipefail

KEY_NAME="ctl01_ed25519"
KEY_COMMENT="ctl01@sherpa-dev"
GIT_ENV="provision/ctl01-git.env"

if [ "$#" -lt 2 ]; then
    echo "Usage: $0 <lab dir> <sherpa command> [args...]" >&2
    exit 2
fi
LAB_DIR="$1"
shift

if [ ! -f "${LAB_DIR}/manifest.toml" ]; then
    echo "${LAB_DIR}/manifest.toml not found: link the dev lab's manifest and provision/ there (see README.md)" >&2
    exit 1
fi

case "$1" in
    up | redeploy | provision)
        if [ ! -f "${LAB_DIR}/${GIT_ENV}" ]; then
            echo "${LAB_DIR}/${GIT_ENV} not found: copy ${GIT_ENV}.example to ${GIT_ENV} in the repository and set GIT_USER_NAME and GIT_USER_EMAIL, ctl01's commit identity (see README.md)" >&2
            exit 1
        fi
        ;;
esac

KEY="${LAB_DIR}/${KEY_NAME}"
if [ ! -f "${KEY}" ]; then
    echo "Making the controller's SSH key ${KEY}" >&2
    ssh-keygen -q -t ed25519 -N "" -C "${KEY_COMMENT}" -f "${KEY}"
elif [ ! -f "${KEY}.pub" ]; then
    ssh-keygen -y -f "${KEY}" > "${KEY}.pub"
fi

cd "${LAB_DIR}"
exec sherpa "$@"
