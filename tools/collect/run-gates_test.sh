#!/usr/bin/env bash
# Tests for run-gates.sh and for the workflow that calls it. The gates are fakes in a
# scratch repository, so nothing is built and no network is used.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/run-gates.sh"
WORKFLOW="$HERE/../../.github/workflows/collect.yml"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/run-gates-test.XXXXXX") || exit 2
trap 'rm -rf "$BASE"' EXIT
FAILS=0
expect() { # name, expected, actual
    if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (want $2, got $3)"; FAILS=$((FAILS + 1)); fi
}

export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.com
unset GITHUB_OUTPUT

mkdir -p "$BASE/bin" "$BASE/work"
# One fake stands for every gate: it records the call and fails or hangs when told to.
cat > "$BASE/bin/fake" <<'FAKE'
#!/usr/bin/env bash
call="$(basename "$0") $*"
echo "$call" >> "$CALLS"
echo "output of $call"
[ -n "${FAIL_ON:-}" ] && case "$call" in *"$FAIL_ON"*) exit 3 ;; esac
[ -n "${HANG_ON:-}" ] && case "$call" in *"$HANG_ON"*) exec sleep 5 ;; esac
exit 0
FAKE
chmod +x "$BASE/bin/fake"
cd "$BASE/work" || exit 2
git init -q -b dev .
mkdir -p target/release tools/infra-gate tools/ci records
cp "$BASE/bin/fake" target/release/mti
cp "$BASE/bin/fake" tools/infra-gate/check.sh
cp "$BASE/bin/fake" tools/ci/no-public-notes.sh
cp "$BASE/bin/fake" "$BASE/bin/cargo"
echo abc123 > tools/ci/verified-head
echo "target/" > .gitignore
echo old > records/changed.md
echo gone > records/removed.md
git add -A && git commit -q -m start
echo new > records/changed.md
rm records/removed.md
echo added > records/added.md
echo "the report" > "$BASE/collect.txt"
export PATH="$BASE/bin:$PATH" CALLS="$BASE/calls" GITHUB_OUTPUT="$BASE/output"
status=$(git status --porcelain)

: > "$CALLS"; : > "$GITHUB_OUTPUT"
"$SCRIPT" collect "$BASE/keep-pass" "$BASE/collect.txt" >/dev/null 2>&1; expect "passing gates exit 0" 0 $?
expect "every gate runs" 8 "$(wc -l < "$CALLS" | tr -d ' ')"
grep -qx "check.sh --hashed --history-since abc123" "$CALLS"; expect "the history gate starts at the verified head" 0 $?
expect "nothing is kept after a pass" no "$([ -e "$BASE/keep-pass" ] && echo yes || echo no)"
expect "no output after a pass" "" "$(cat "$GITHUB_OUTPUT")"

: > "$CALLS"
out=$(FAIL_ON="clippy" "$SCRIPT" collect "$BASE/keep" "$BASE/collect.txt" "$BASE/absent.json" 2>&1); expect "a failed gate exits 1" 1 $?
echo "$out" | grep -q "::error::The gate failed: cargo clippy --locked --all-targets -- -D warnings (exit 3)"; expect "the failed gate is named" 0 $?
expect "no gate runs after a failure" 5 "$(wc -l < "$CALLS" | tr -d ' ')"
grep -q "output of cargo clippy" "$BASE/keep/gate-report.txt"; expect "the gate report holds the output" 0 $?
expect "the report is kept" "the report" "$(cat "$BASE/keep/collect.txt")"
echo "$out" | grep -q "::warning::the report $BASE/absent.json could not be kept"; expect "a missing report is named" 0 $?
expect "the workflow is told" "gate_failed=true" "$(cat "$GITHUB_OUTPUT")"
expect "the real index and files are untouched" "$status" "$(git status --porcelain)"
git clone -q "$BASE/work" "$BASE/restored"
git -C "$BASE/restored" apply "$BASE/keep/batch.patch"; expect "the patch applies" 0 $?
expect "a changed file is kept" new "$(cat "$BASE/restored/records/changed.md")"
expect "a new file is kept" added "$(cat "$BASE/restored/records/added.md")"
expect "a removal is kept" no "$([ -e "$BASE/restored/records/removed.md" ] && echo yes || echo no)"

unset GITHUB_OUTPUT
out=$(HANG_ON="validate" GATE_TIMEOUT=1 "$SCRIPT" collect "$BASE/keep-slow" 2>&1); expect "a hung gate exits 1" 1 $?
echo "$out" | grep -q "mti validate (did not finish in time)"; expect "the time limit is the reason" 0 $?

mv tools/ci/verified-head "$BASE/verified-head"
out=$("$SCRIPT" collect "$BASE/keep-head" 2>&1); expect "a missing verified head exits 1" 1 $?
echo "$out" | grep -q "The gate failed: reading tools/ci/verified-head"; expect "the missing file is named" 0 $?
mv "$BASE/verified-head" tools/ci/verified-head

echo blocked > "$BASE/not-a-folder"
out=$(FAIL_ON="validate" "$SCRIPT" collect "$BASE/not-a-folder" 2>&1); expect "a failed save exits 1" 1 $?
echo "$out" | grep -q "could not be saved in full"; expect "a failed save is said" 0 $?

: > "$CALLS"
"$SCRIPT" recheck "$BASE/keep-recheck-pass" >/dev/null 2>&1; expect "passing recheck gates exit 0" 0 $?
expect "a recheck runs its four gates" 4 "$(wc -l < "$CALLS" | tr -d ' ')"
out=$(FAIL_ON="build --check" "$SCRIPT" recheck "$BASE/keep-recheck" "$BASE/collect.txt" 2>&1); expect "a failed recheck gate exits 1" 1 $?
grep -q "records/added.md" "$BASE/keep-recheck/batch.patch"; expect "a failed recheck keeps its changes" 0 $?

"$SCRIPT" >/dev/null 2>&1; expect "no argument is a usage error" 2 $?
"$SCRIPT" other "$BASE/keep-other" >/dev/null 2>&1; expect "an unknown gate set is a usage error" 2 $?

# The workflow runs the gates through the script and keeps what a failure left.
grep -qF 'tools/collect/run-gates.sh collect "$RUNNER_TEMP/gate-failed"' "$WORKFLOW"; expect "the workflow runs the gates through the script" 0 $?
grep -qF 'run-gates.sh recheck "$RUNNER_TEMP/gate-failed"' "$WORKFLOW"; expect "the recheck runs its gates through the script" 0 $?
grep -qF 'name: gate-failed-recheck' "$WORKFLOW"; expect "the recheck artifact has its name" 0 $?
grep -qF "if: failure() && steps.gates.outputs.gate_failed == 'true'" "$WORKFLOW"; expect "the artifact is kept after a failed gate" 0 $?
grep -qF 'name: gate-failed-batch' "$WORKFLOW"; expect "the artifact has its name" 0 $?

if [ "$FAILS" -ne 0 ]; then
    echo "$FAILS test(s) failed"
    exit 1
fi
echo "all run-gates tests passed"
