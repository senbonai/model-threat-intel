#!/usr/bin/env bash
# Copies the records that open batch pull requests hold, and dev does not, into
# <dir>/records for `mti collect --held`. A batch whose records are all on dev is closed.
# Run from the repository root.
#
# Usage: held-batches.sh <dir>
set -euo pipefail

if [ $# -ne 1 ]; then
    echo "usage: held-batches.sh <dir>" >&2
    exit 2
fi
dir=$1
mkdir -p "$dir/records"

batches=$(timeout 60 gh pr list --base dev --state open --limit 100 \
    --json number,headRefName,isCrossRepository \
    --jq '.[] | select((.isCrossRepository | not) and (.headRefName | startswith("collect/"))) | "\(.number) \(.headRefName)"')

[ -z "$batches" ] && exit 0
timeout 60 git fetch -q origin dev
while read -r number ref; do
    timeout 60 git fetch -q origin "$ref"
    files=$(git diff --name-only --diff-filter=A "origin/dev...FETCH_HEAD" -- records)
    [ -z "$files" ] && continue
    waiting=0
    while read -r file; do
        git cat-file -e "origin/dev:$file" 2>/dev/null && continue
        mkdir -p "$dir/$(dirname "$file")"
        git show "FETCH_HEAD:$file" >"$dir/$file"
        waiting=$((waiting + 1))
    done <<<"$files"
    echo "Open batch #$number holds $waiting records."
    if [ "$waiting" -eq 0 ]; then
        timeout 60 gh pr close "$number" --delete-branch \
            --comment "Every record in this batch is on dev now."
    fi
done <<<"$batches"
