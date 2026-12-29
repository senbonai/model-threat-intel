#!/usr/bin/env bash
# The private store holds what the public archive must not: each record's full summary,
# history and paid fields. This clones it before a collect run and pushes what the run wrote.
# It never prints what a file holds.
#
# Usage: private-store.sh clone <dir>
#        private-store.sh push <dir> [--dry-run]
# PRIVATE_STORE_TOKEN holds a fine grained token with read and write access to the contents of
# that one repository only.
set -euo pipefail

usage() {
    echo "usage: private-store.sh clone <dir> | push <dir> [--dry-run]" >&2
    exit 2
}
[ $# -ge 2 ] || usage
action=$1
dir=$2
dry=${3:-}
repo=${PRIVATE_STORE_REPO:-https://github.com/senbonai/model-threat-intel-private.git}

if [ -z "${PRIVATE_STORE_TOKEN:-}" ]; then
    echo "error: PRIVATE_STORE_TOKEN is not set, so the private halves cannot be stored" >&2
    exit 1
fi
# The token travels in the environment, so it is never in an address, an argument or the clone.
basic=$(printf 'x-access-token:%s' "$PRIVATE_STORE_TOKEN" | base64 | tr -d '\n')
export GIT_CONFIG_COUNT=1
export GIT_CONFIG_KEY_0=http.https://github.com/.extraheader
export GIT_CONFIG_VALUE_0="Authorization: Basic $basic"
export GIT_TERMINAL_PROMPT=0
as_bot=(-c user.name=senbon-intel-bot -c user.email=intel-bot@senbon.dev)

case $action in
clone)
    timeout 90 git clone -q --branch dev "$repo" "$dir"
    echo "private store opened"
    ;;
push)
    git -C "$dir" add -- records 2>/dev/null || true
    if git -C "$dir" diff --cached --quiet; then
        echo "private store: nothing new to push"
        # A dry run still proves the token may write.
        [ "$dry" = --dry-run ] && timeout 90 git -C "$dir" push -q --dry-run origin dev
        exit 0
    fi
    count=$(git -C "$dir" diff --cached --name-only | wc -l | tr -d ' ')
    git -C "$dir" "${as_bot[@]}" commit -q -m "data: private halves from the daily collection"
    if [ "$dry" = --dry-run ]; then
        timeout 90 git -C "$dir" push -q --dry-run origin dev
        echo "private store: dry run, $count files would be pushed"
        exit 0
    fi
    if ! timeout 90 git -C "$dir" push -q origin dev; then
        echo "private store: the push was refused, so the newer commits are merged first" >&2
        timeout 90 git -C "$dir" "${as_bot[@]}" pull -q --no-rebase --no-edit origin dev
        timeout 90 git -C "$dir" push -q origin dev
    fi
    echo "private store: $count files pushed"
    ;;
*)
    usage
    ;;
esac
