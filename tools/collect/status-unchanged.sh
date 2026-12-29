#!/usr/bin/env bash
# Succeeds when the commits since <base> change nothing but the status_checked date of
# existing records, which is a recheck that found no status change.
#
# Usage: status-unchanged.sh <base>
set -euo pipefail

if [ $# -ne 1 ]; then
    echo "usage: status-unchanged.sh <base>" >&2
    exit 2
fi
base=$1

changes=$(git diff --name-status "$base" HEAD)
[ -n "$changes" ] || exit 1
# Only modified files under records/: nothing added, removed or elsewhere.
if printf '%s\n' "$changes" | grep -qvE $'^M\trecords/'; then
    exit 1
fi
lines=$(git diff -U0 "$base" HEAD -- records)
others=$(printf '%s\n' "$lines" |
    grep -E '^[+-]' |
    grep -vE '^(\+\+\+ b/|--- a/)' |
    grep -vE '^[+-]status_checked = [0-9]{4}-[0-9]{2}-[0-9]{2}$' || true)
[ -z "$others" ]
