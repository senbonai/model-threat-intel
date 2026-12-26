#!/usr/bin/env bash
# Saves what a run wrote and had not delivered, from the repository root, for the
# workflow to keep as an artifact: a patch from the commit the run started from to
# the files as they are now (committed or not), any half built files, and the run's
# reports.
#
# Usage: keep-work.sh <keep-dir> <base-ref> [report file...]
set -uo pipefail

if [ $# -lt 2 ]; then
    echo "usage: keep-work.sh <keep-dir> <base-ref> [report file...]" >&2
    exit 2
fi
keep=$1
base=$2
shift 2

saved=yes
mkdir -p "$keep" || saved=no
# The merge base, so that commits fetched since the run started are not undone.
if from=$(git merge-base HEAD "$base"); then
    # A separate index takes in new and removed files without touching the real one.
    index=$(mktemp -u)
    {
        GIT_INDEX_FILE=$index git read-tree HEAD &&
            GIT_INDEX_FILE=$index git add -A &&
            GIT_INDEX_FILE=$index git diff --cached --binary "$from" > "$keep/batch.patch"
    } || saved=no
    rm -f "$index"
    [ -s "$keep/batch.patch" ] || rm -f "$keep/batch.patch"
else
    saved=no
fi
if [ -d .mti-staging ]; then
    cp -r .mti-staging "$keep/staging" || saved=no
fi
for report in "$@"; do
    cp "$report" "$keep/" || echo "::warning::the report $report could not be kept"
done

held=$(ls -A "$keep" 2>/dev/null)
if [ -n "$held" ] && [ -n "${GITHUB_OUTPUT:-}" ]; then
    echo "kept=true" >> "$GITHUB_OUTPUT"
fi
if [ "$saved" = no ]; then
    echo "::error::What the run wrote could not be saved in full."
    exit 1
fi
if [ -n "$held" ]; then
    echo "Kept for this run's artifact: $(echo "$held" | tr '\n' ' ')"
else
    echo "There was nothing to keep."
fi
