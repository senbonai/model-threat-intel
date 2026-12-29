#!/usr/bin/env bash
# The private store holds what the public archive must not: each record's full summary,
# history and paid fields. This clones it before a collect run and pushes what the run wrote.
# It never prints what a file holds.
#
# Usage: private-store.sh clone <dir>
#        private-store.sh push <dir> [--dry-run]
# PRIVATE_STORE_KEY holds the deploy key, which can write to that one repository only.
set -euo pipefail

usage() {
    echo "usage: private-store.sh clone <dir> | push <dir> [--dry-run]" >&2
    exit 2
}
[ $# -ge 2 ] || usage
action=$1
dir=$2
dry=${3:-}
repo=${PRIVATE_STORE_REPO:-ssh://github.com/senbonai/model-threat-intel-private.git}

if [ -z "${PRIVATE_STORE_KEY:-}" ]; then
    echo "error: PRIVATE_STORE_KEY is not set, so the private halves cannot be stored" >&2
    exit 1
fi
work=$(mktemp -d "${TMPDIR:-/tmp}/private-store.XXXXXX")
trap 'rm -rf "$work"' EXIT
(umask 077 && printf '%s\n' "$PRIVATE_STORE_KEY" >"$work/key")
# GitHub's published host key, so the connection is never trusted on first sight.
echo "github.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl" >"$work/hosts"
export GIT_SSH_COMMAND="ssh -o User=git -i $work/key -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=$work/hosts -o ConnectTimeout=20"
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
        # A dry run still proves the key may write.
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
