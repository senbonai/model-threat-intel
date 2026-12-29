#!/usr/bin/env bash
# Tests for push-batch.sh and for the workflow that calls it. The remote is a bare
# repository on disk, so no network is used and no token is needed.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/push-batch.sh"
WORKFLOW="$HERE/../../.github/workflows/collect.yml"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/push-batch-test.XXXXXX") || exit 2
trap 'rm -rf "$BASE"' EXIT
FAILS=0
expect() { # name, expected, actual
    if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (want $2, got $3)"; FAILS=$((FAILS + 1)); fi
}

export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.com
unset GITHUB_OUTPUT

git init -q --bare -b dev "$BASE/remote.git"
git clone -q "$BASE/remote.git" "$BASE/work" 2>/dev/null
cd "$BASE/work" || exit 2
git checkout -q -b dev
echo start > README.md
git add README.md && git commit -q -m start && git push -q origin dev
# Another batch already holds a branch name.
git checkout -q -b taken
echo theirs > theirs.md
git add theirs.md && git commit -q -m theirs && git push -q origin taken
held=$(git -C "$BASE/remote.git" rev-parse taken)
git checkout -q -b batch dev
mkdir records
echo "a record" > records/one.md
git add records && git commit -q -m "Collect candidate records"
echo "the report" > "$BASE/collect.txt"

export GITHUB_OUTPUT="$BASE/output"
: > "$GITHUB_OUTPUT"
"$SCRIPT" free "$BASE/keep-free" "$BASE/collect.txt" >/dev/null 2>&1; expect "a free name exits 0" 0 $?
expect "the commit is on the remote" "$(git rev-parse HEAD)" "$(git -C "$BASE/remote.git" rev-parse free)"
expect "nothing is kept after a push" no "$([ -e "$BASE/keep-free" ] && echo yes || echo no)"
expect "no output after a push" "" "$(cat "$GITHUB_OUTPUT")"

out=$("$SCRIPT" taken "$BASE/keep" "$BASE/collect.txt" "$BASE/absent.json" 2>&1); expect "a taken name exits 1" 1 $?
expect "the other batch is untouched" "$held" "$(git -C "$BASE/remote.git" rev-parse taken)"
echo "$out" | grep -q "::error::The batch could not be pushed to taken (git push exit 1)"; expect "the reason is given" 0 $?
echo "$out" | grep -q "::warning::the report $BASE/absent.json could not be kept"; expect "a missing report is named" 0 $?
expect "the report is kept" "the report" "$(cat "$BASE/keep/collect.txt")"
expect "the workflow is told" "unpushed=true" "$(cat "$GITHUB_OUTPUT")"
git checkout -q -b restored dev
git am -q "$BASE/keep/batch.patch"; expect "the patch applies to dev" 0 $?
expect "the patch holds the record" "a record" "$(cat records/one.md)"

# A push that hangs is stopped, and the records are still kept.
printf '#!/bin/sh\nsleep 5\n' > "$BASE/remote.git/hooks/pre-receive"
chmod +x "$BASE/remote.git/hooks/pre-receive"
unset GITHUB_OUTPUT
out=$(PUSH_TIMEOUT=1 "$SCRIPT" slow "$BASE/keep-slow" 2>&1); expect "a hung push exits 1" 1 $?
echo "$out" | grep -q "it did not finish in time"; expect "the time limit is the reason" 0 $?
expect "a hung push keeps the patch" yes "$([ -s "$BASE/keep-slow/batch.patch" ] && echo yes || echo no)"

"$SCRIPT" only-one >/dev/null 2>&1; expect "too few arguments is a usage error" 2 $?

# The workflow gives each run its own branch and keeps what could not be pushed.
# shellcheck disable=SC2016 # these are literal workflow lines
grep -qF 'branch="recheck/$(date -u +%F)-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"' "$WORKFLOW"; expect "the recheck branch is named for the run" 0 $?
grep -qF 'tools/collect/push-batch.sh "$branch" "$RUNNER_TEMP/unpushed" "$RUNNER_TEMP/recheck.txt"' "$WORKFLOW"; expect "the recheck pushes through the script" 0 $?
grep -qF 'name: unpushed-recheck' "$WORKFLOW"; expect "the recheck artifact has its name" 0 $?
grep -qF 'stamp="$day-${GITHUB_RUN_ID:-0}-${GITHUB_RUN_ATTEMPT:-0}"' "$(dirname "$SCRIPT")/open-batches.sh"; expect "the branch is named for the run" 0 $?
grep -qF 'tools/collect/open-batches.sh "$RUNNER_TEMP/tickets.json" "$RUNNER_TEMP/unpushed"' "$WORKFLOW"; expect "the workflow pushes through the script" 0 $?
grep -qF "if: failure() && steps.pr.outputs.unpushed == 'true'" "$WORKFLOW"; expect "the artifact is kept after a failed push" 0 $?
grep -qF 'path: ${{ runner.temp }}/unpushed' "$WORKFLOW"; expect "the artifact holds the kept folder" 0 $?

if [ "$FAILS" -ne 0 ]; then
    echo "$FAILS test(s) failed"
    exit 1
fi
echo "all push-batch tests passed"
