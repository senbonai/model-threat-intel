#!/usr/bin/env bash
# Pushes the collector's commit to its own branch. A push that fails must not lose the
# records, so the commit is saved as a patch, with the run's reports, for the workflow
# to keep as an artifact.
#
# Usage: push-batch.sh <branch> <keep-dir> [report file...]
set -euo pipefail

if [ $# -lt 2 ]; then
    echo "usage: push-batch.sh <branch> <keep-dir> [report file...]" >&2
    exit 2
fi
branch=$1
keep=$2
shift 2

code=0
timeout "${PUSH_TIMEOUT:-120}" git push origin "HEAD:refs/heads/$branch" || code=$?
[ "$code" -eq 0 ] && exit 0

mkdir -p "$keep"
git format-patch -1 --stdout HEAD > "$keep/batch.patch"
for report in "$@"; do
    cp "$report" "$keep/" || echo "::warning::the report $report could not be kept"
done
if [ -n "${GITHUB_OUTPUT:-}" ]; then
    echo "unpushed=true" >> "$GITHUB_OUTPUT"
fi
reason="git push exit $code"
[ "$code" -eq 124 ] && reason="it did not finish in time"
echo "::error::The batch could not be pushed to $branch ($reason). No pull request was opened. The records are in batch.patch in this run's artifact; apply them to dev with: git am batch.patch"
exit 1
