#!/usr/bin/env bash
# Tests for keep-work.sh, against a scratch repository.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/keep-work.sh"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/keep-work-test.XXXXXX") || exit 2
trap 'rm -rf "$BASE"' EXIT
FAILS=0
expect() { # name, expected, actual
    if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (want $2, got $3)"; FAILS=$((FAILS + 1)); fi
}
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.com
unset GITHUB_OUTPUT
there() { [ -e "$1" ] && echo yes || echo no; }

git init -q -b dev "$BASE/work"
cd "$BASE/work" || exit 2
mkdir records
echo old > records/changed.md
echo gone > records/removed.md
echo ".mti-staging/" > .gitignore
git add -A && git commit -q -m start
git branch start
export GITHUB_OUTPUT="$BASE/output"

: > "$GITHUB_OUTPUT"
out=$("$SCRIPT" "$BASE/keep-none" start 2>&1); expect "an untouched tree exits 0" 0 $?
echo "$out" | grep -q "There was nothing to keep."; expect "and says there is nothing" 0 $?
expect "and asks for no upload" "" "$(cat "$GITHUB_OUTPUT")"

# The run commits some of its work, writes more, and dev moves on meanwhile.
git checkout -q -b batch
echo committed > records/committed.md
git add -A && git commit -q -m batch
git checkout -q dev
echo theirs > records/theirs.md
git add -A && git commit -q -m theirs
git checkout -q batch
echo new > records/changed.md
rm records/removed.md
echo added > records/added.md
mkdir .mti-staging && echo half > .mti-staging/half.json
echo "the report" > "$BASE/collect.txt"
status=$(git status --porcelain)

: > "$GITHUB_OUTPUT"
out=$("$SCRIPT" "$BASE/keep" dev "$BASE/collect.txt" "$BASE/absent.json" 2>&1); expect "unfinished work exits 0" 0 $?
expect "the upload is asked for" "kept=true" "$(cat "$GITHUB_OUTPUT")"
expect "the report is kept" "the report" "$(cat "$BASE/keep/collect.txt")"
expect "half built files are kept" half "$(cat "$BASE/keep/staging/half.json")"
echo "$out" | grep -q "::warning::the report $BASE/absent.json could not be kept"; expect "a missing report is named" 0 $?
expect "the real index and files are untouched" "$status" "$(git status --porcelain)"
grep -q theirs "$BASE/keep/batch.patch"; expect "newer work on dev is not undone" 1 $?
git clone -q -b start "$BASE/work" "$BASE/restored"
git -C "$BASE/restored" apply "$BASE/keep/batch.patch"; expect "the patch applies to the starting commit" 0 $?
expect "committed work is kept" committed "$(cat "$BASE/restored/records/committed.md")"
expect "a changed file is kept" new "$(cat "$BASE/restored/records/changed.md")"
expect "a new file is kept" added "$(cat "$BASE/restored/records/added.md")"
expect "a removal is kept" no "$(there "$BASE/restored/records/removed.md")"

unset GITHUB_OUTPUT
out=$("$SCRIPT" "$BASE/keep-bad" no-such-ref "$BASE/collect.txt" 2>&1); expect "an unknown base exits 1" 1 $?
echo "$out" | grep -q "could not be saved in full"; expect "and says so" 0 $?
echo blocked > "$BASE/not-a-folder"
"$SCRIPT" "$BASE/not-a-folder" dev >/dev/null 2>&1; expect "a failed save exits 1" 1 $?
"$SCRIPT" only-one >/dev/null 2>&1; expect "too few arguments is a usage error" 2 $?

if [ "$FAILS" -ne 0 ]; then
    echo "$FAILS test(s) failed"
    exit 1
fi
echo "all keep-work tests passed"
