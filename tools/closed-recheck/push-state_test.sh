#!/usr/bin/env bash
# Tests for push-state.sh. The remote is a bare repository on disk.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/push-state.sh"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/push-state-test.XXXXXX") || exit 2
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
export GITHUB_OUTPUT="$BASE/output"

# A fresh remote, the job's clone with its state commit, and a second clone that can move dev.
setup() {
    cd "$BASE" || exit 2
    rm -rf remote.git job other keep
    git init -q --bare -b dev remote.git
    git clone -q remote.git other 2>/dev/null
    (cd other && git checkout -q -b dev && mkdir state && echo '{}' > state/closed.json &&
        git add -A && git commit -q -m start && git push -q origin dev)
    git clone -q remote.git job
    cd job || exit 2
    echo '{"checked":1}' > state/closed.json
    git commit -q -am state
    : > "$GITHUB_OUTPUT"
}
move_dev() { # file, content
    (cd "$BASE/other" && echo "$2" > "$1" && git add -A && git commit -q -m theirs && git push -q origin dev)
}
refuse() { # hook body
    printf '#!/bin/sh\n%s\n' "$1" > "$BASE/remote.git/hooks/pre-receive"
    chmod +x "$BASE/remote.git/hooks/pre-receive"
}
tip() { git -C "$BASE/remote.git" show "dev:$1"; }

setup
"$SCRIPT" "$BASE/keep" >/dev/null 2>&1; expect "a clean push exits 0" 0 $?
expect "the state is on dev" '{"checked":1}' "$(tip state/closed.json)"
expect "nothing is kept" no "$(there "$BASE/keep")"
expect "no upload is asked for" "" "$(cat "$GITHUB_OUTPUT")"

setup
move_dev theirs.md theirs
"$SCRIPT" "$BASE/keep" >/dev/null 2>&1; expect "a moved dev is rebased onto and pushed" 0 $?
expect "their commit stays" theirs "$(tip theirs.md)"
expect "the state lands on top" '{"checked":1}' "$(tip state/closed.json)"

setup
move_dev state/closed.json '{"checked":2}'
out=$("$SCRIPT" "$BASE/keep" 2>&1); expect "a conflict exits 1" 1 $?
echo "$out" | grep -q "conflicts with a newer commit on dev"; expect "the conflict is named" 0 $?
expect "no rebase is left open" no "$(there .git/rebase-merge)"
expect "dev keeps the newer state" '{"checked":2}' "$(tip state/closed.json)"
expect "the state is kept" '{"checked":1}' "$(cat "$BASE/keep/state/closed.json")"
grep -q '+{"checked":1}' "$BASE/keep/state.patch"; expect "the patch is kept" 0 $?
expect "the upload is asked for" "unpushed=true" "$(cat "$GITHUB_OUTPUT")"

setup
refuse "echo try >> $BASE/tries; exit 1"
: > "$BASE/tries"
out=$("$SCRIPT" "$BASE/keep" 2>&1); expect "a push that is always refused exits 1" 1 $?
expect "it is tried three times" 3 "$(wc -l < "$BASE/tries" | tr -d ' ')"
echo "$out" | grep -q "the push failed 3 times"; expect "the count is given" 0 $?

setup
refuse "exit 1"
git remote set-url --push origin "$BASE/remote.git"
git remote set-url origin "$BASE/nowhere.git"
PUSH_ATTEMPTS=2 "$SCRIPT" "$BASE/keep" >/dev/null 2>&1; expect "a fetch that fails still ends" 1 $?
expect "and keeps the state" yes "$(there "$BASE/keep/state.patch")"

setup
refuse "sleep 5"
unset GITHUB_OUTPUT
PUSH_ATTEMPTS=1 PUSH_TIMEOUT=1 "$SCRIPT" "$BASE/keep" >/dev/null 2>&1; expect "a hung push exits 1" 1 $?
expect "and keeps the state" yes "$(there "$BASE/keep/state.patch")"

echo blocked > "$BASE/not-a-folder"
out=$(PUSH_ATTEMPTS=1 PUSH_TIMEOUT=1 "$SCRIPT" "$BASE/not-a-folder" 2>&1); expect "a failed save exits 1" 1 $?
echo "$out" | grep -q "nor saved in full"; expect "and says so" 0 $?
"$SCRIPT" >/dev/null 2>&1; expect "no argument is a usage error" 2 $?

if [ "$FAILS" -ne 0 ]; then
    echo "$FAILS test(s) failed"
    exit 1
fi
echo "all push-state tests passed"
