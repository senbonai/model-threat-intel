#!/usr/bin/env bash
# Tests for open-issues.sh. A fake gh on the PATH records each call and answers from a
# fixture, so no network is used and no token is needed.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/open-issues.sh"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/closed-issues-test.XXXXXX") || exit 2
trap 'rm -rf "$BASE"' EXIT
FAILS=0
expect() { # name, expected exit, actual exit
    if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (want $2, got $3)"; FAILS=$((FAILS + 1)); fi
}

mkdir -p "$BASE/bin"
cat > "$BASE/bin/gh" <<'EOF'
#!/usr/bin/env bash
echo "$*" >> "$GH_LOG"
case "$1 $2" in
  "label create") [ "${GH_FAIL_LABEL:-}" = "yes" ] && exit 1; exit 0 ;;
  "issue list") if [ "${GH_LIST_FULL:-}" = "yes" ]; then
                  jq -n '[range(1000) | {title: "x"}]'
                else cat "$GH_EXISTING"; fi; exit 0 ;;
  "issue create") [ "${GH_FAIL_CREATE:-}" = "yes" ] && exit 1; exit 0 ;;
esac
exit 9
EOF
chmod +x "$BASE/bin/gh"
export PATH="$BASE/bin:$PATH" GITHUB_REPOSITORY="example/archive" GH_LOG="$BASE/gh.log" GH_EXISTING="$BASE/existing.json"
export TMPDIR="$BASE"

OPENED="$BASE/opened.json"
cat > "$OPENED" <<'EOF'
{"format":"mti-recheck-opened/1","run_date":"2026-12-27","opened":[
 {"repo":"acme/new-model","reason_closed":"gated","first_closed":"2026-12-01","opened_on":"2026-12-27","categories":["MT-EXEC-DESERIALISE"]},
 {"repo":"acme/old-model","reason_closed":"refused","first_closed":"2026-11-01","opened_on":"2026-12-20","categories":[]}
]}
EOF
echo '[{"title":"Reopened closed repository: acme/old-model"}]' > "$GH_EXISTING"

out=$("$SCRIPT" "$OPENED" 2>&1); expect "first run exits 0" 0 $?
echo "$out" | grep -q "issues opened: 1; already open: 1"; expect "first run opens one and skips one" 0 $?
creates=$(grep -c "^issue create" "$GH_LOG"); expect "exactly one issue create" 1 "$creates"
grep -q "Reopened closed repository: acme/new-model" "$GH_LOG"; expect "the new repository is the one created" 0 $?

# A rerun, after the first run's issue exists, opens nothing.
: > "$GH_LOG"
echo '[{"title":"Reopened closed repository: acme/old-model"},{"title":"Reopened closed repository: acme/new-model"}]' > "$GH_EXISTING"
out=$("$SCRIPT" "$OPENED" 2>&1); expect "rerun exits 0" 0 $?
creates=$(grep -c "^issue create" "$GH_LOG" || true); expect "rerun creates no issue" 0 "$creates"

# A repository with no categories still gets its issue body.
: > "$GH_LOG"; echo '[]' > "$GH_EXISTING"
"$SCRIPT" "$OPENED" >/dev/null 2>&1; expect "empty list opens both" 0 $?
creates=$(grep -c "^issue create" "$GH_LOG" || true); expect "empty list creates two" 2 "$creates"

EMPTY="$BASE/empty.json"
echo '{"format":"mti-recheck-opened/1","run_date":"2026-12-27","opened":[]}' > "$EMPTY"
"$SCRIPT" "$EMPTY" >/dev/null 2>&1; expect "empty opened list exits 0" 0 $?

"$SCRIPT" >/dev/null 2>&1; expect "no argument is a usage error" 1 $?
"$SCRIPT" "$BASE/missing.json" >/dev/null 2>&1; expect "missing opened list is an error" 1 $?
echo '{"format":"other/1","opened":[]}' > "$BASE/wrong.json"
"$SCRIPT" "$BASE/wrong.json" >/dev/null 2>&1; expect "wrong format is an error" 1 $?
echo 'not json' > "$BASE/bad.json"
"$SCRIPT" "$BASE/bad.json" >/dev/null 2>&1; expect "invalid JSON is an error" 1 $?
(unset GITHUB_REPOSITORY; "$SCRIPT" "$OPENED" >/dev/null 2>&1); expect "no repository is an error" 1 $?
GH_FAIL_LABEL=yes "$SCRIPT" "$OPENED" >/dev/null 2>&1; expect "label failure is an error" 1 $?
GH_LIST_FULL=yes "$SCRIPT" "$OPENED" >/dev/null 2>&1; expect "a full list page is an error" 1 $?
GH_FAIL_CREATE=yes "$SCRIPT" "$OPENED" >/dev/null 2>&1; expect "create failure is an error" 1 $?

if [ "$FAILS" -gt 0 ]; then echo "$FAILS test(s) failed"; exit 1; fi
echo "all tests passed"
