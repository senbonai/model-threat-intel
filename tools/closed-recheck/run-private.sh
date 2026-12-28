#!/usr/bin/env bash
# Runs the closed-repository recheck so that nothing public names a repository. The state is
# committed encrypted, the collector's own output goes to a private file, and only counts are
# printed. Needs STATE_KEY in the environment.
#
# Usage: run-private.sh recheck SEALED_STATE WORK_DIR MTI
#        run-private.sh seal PLAIN SEALED
#        run-private.sh unseal SEALED PLAIN
set -euo pipefail
umask 077

fail() { echo "error: $*" >&2; exit 1; }

key=${STATE_KEY:-}
[ "${#key}" -ge 32 ] || fail "STATE_KEY is not set, or is shorter than 32 characters"

cipher() { openssl enc -aes-256-cbc -pbkdf2 -iter 600000 -md sha256 -a -pass env:STATE_KEY "$@"; }

seal() { # plain, sealed
    cipher -salt -in "$1" -out "$2.tmp" || { rm -f "$2.tmp"; fail "could not encrypt into $2"; }
    mv "$2.tmp" "$2"
}

unseal() { # sealed, plain
    [ -f "$1" ] || fail "the sealed state $1 does not exist"
    cipher -d -in "$1" -out "$2" 2>/dev/null || { rm -f "$2"; fail "could not decrypt $1; check STATE_KEY"; }
}

recheck() { # sealed, work dir, mti
    local sealed=$1 work=$2 mti=$3 status=0
    mkdir -p "$work"
    unseal "$sealed" "$work/closed.json"
    jq -e '.entries' "$work/closed.json" >/dev/null 2>&1 || fail "the state in $sealed is not a recheck state"
    cp "$work/closed.json" "$work/before.json"
    "$mti" recheck-closed --state "$work/closed.json" --opened "$work/opened.json" >"$work/run.log" 2>&1 || status=$?
    cmp -s "$work/before.json" "$work/closed.json" || seal "$work/closed.json" "$sealed"
    echo "repositories on the schedule, by last answer:"
    jq -r '.entries | group_by(.last_status) | map("  \(.[0].last_status): \(length)") | .[]' "$work/closed.json"
    if [ -f "$work/opened.json" ]; then
        echo "open and waiting for a scan: $(jq '.opened | length' "$work/opened.json")"
    fi
    if [ "$status" -ne 0 ]; then
        seal "$work/run.log" "$work/run.log.enc"
        echo "error: the recheck exited with code $status; its output is in the encrypted run log" >&2
        exit "$status"
    fi
}

case "${1:-}" in
    recheck) [ $# -eq 4 ] || fail "usage: run-private.sh recheck SEALED_STATE WORK_DIR MTI"; recheck "$2" "$3" "$4" ;;
    seal) [ $# -eq 3 ] || fail "usage: run-private.sh seal PLAIN SEALED"; seal "$2" "$3" ;;
    unseal) [ $# -eq 3 ] || fail "usage: run-private.sh unseal SEALED PLAIN"; unseal "$2" "$3" ;;
    *) fail "usage: run-private.sh recheck|seal|unseal ..." ;;
esac
