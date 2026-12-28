#!/usr/bin/env bash
# Tests for run-private.sh. A fake collector rewrites the state and prints a repository name,
# and the tests check that the name never reaches the output or the sealed files.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/run-private.sh"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/run-private-test.XXXXXX") || exit 2
trap 'rm -rf "$BASE"' EXIT
FAILS=0
expect() { # name, expected, actual
    if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (want $2, got $3)"; FAILS=$((FAILS + 1)); fi
}
export STATE_KEY=0123456789abcdef0123456789abcdef
NAME=someowner/secret-repo

cat >"$BASE/mti" <<'FAKE'
#!/usr/bin/env bash
while [ $# -gt 0 ]; do
    case "$1" in
        --state) state=$2; shift ;;
        --opened) opened=$2; shift ;;
    esac
    shift
done
echo "checked someowner/secret-repo"
echo "could not check someowner/secret-repo" >&2
if [ -z "${FAKE_UNCHANGED:-}" ]; then
    jq '.entries[0].last_status = "open"' "$state" >"$state.new" && mv "$state.new" "$state"
fi
echo '{"opened":[{"repo":"someowner/secret-repo"}]}' >"$opened"
exit "${FAKE_EXIT:-0}"
FAKE
chmod +x "$BASE/mti"

printf '{"entries":[{"repo":"%s","last_status":"closed"}]}\n' "$NAME" >"$BASE/plain.json"
"$SCRIPT" seal "$BASE/plain.json" "$BASE/state.enc"
expect "the sealed state does not name the repository" 0 "$(grep -c "$NAME" "$BASE/state.enc")"
"$SCRIPT" unseal "$BASE/state.enc" "$BASE/back.json"
expect "unsealing gives the state back" yes "$(cmp -s "$BASE/plain.json" "$BASE/back.json" && echo yes || echo no)"

out=$("$SCRIPT" recheck "$BASE/state.enc" "$BASE/work" "$BASE/mti" 2>&1)
expect "a run succeeds" 0 $?
expect "its output names no repository" 0 "$(grep -c "$NAME" <<<"$out")"
expect "it counts the open ones" 1 "$(grep -c '^open and waiting for a scan: 1$' <<<"$out")"
expect "it counts by last answer" 1 "$(grep -c '^  open: 1$' <<<"$out")"
"$SCRIPT" unseal "$BASE/state.enc" "$BASE/after.json"
expect "the new state is sealed back" open "$(jq -r '.entries[0].last_status' "$BASE/after.json")"

cp "$BASE/state.enc" "$BASE/kept.enc"
FAKE_UNCHANGED=1 "$SCRIPT" recheck "$BASE/state.enc" "$BASE/work2" "$BASE/mti" >/dev/null 2>&1
expect "an unchanged state is not rewritten" yes "$(cmp -s "$BASE/kept.enc" "$BASE/state.enc" && echo yes || echo no)"

out=$(FAKE_EXIT=3 "$SCRIPT" recheck "$BASE/state.enc" "$BASE/work3" "$BASE/mti" 2>&1)
expect "a failed run keeps its exit code" 3 $?
expect "a failed run names no repository" 0 "$(grep -c "$NAME" <<<"$out")"
expect "a failed run keeps an encrypted log" 0 "$(grep -c "$NAME" "$BASE/work3/run.log.enc")"
"$SCRIPT" unseal "$BASE/work3/run.log.enc" "$BASE/log.txt"
expect "the log can be read with the key" 2 "$(grep -c "$NAME" "$BASE/log.txt")"

out=$(STATE_KEY=ffffffffffffffffffffffffffffffff "$SCRIPT" recheck "$BASE/state.enc" "$BASE/work4" "$BASE/mti" 2>&1)
expect "a wrong key stops the run" 1 $?
out=$(STATE_KEY=short "$SCRIPT" seal "$BASE/plain.json" "$BASE/x.enc" 2>&1)
expect "a short key is refused" 1 $?
out=$("$SCRIPT" recheck "$BASE/missing.enc" "$BASE/work5" "$BASE/mti" 2>&1)
expect "a missing state stops the run" 1 $?
printf '{"other":1}\n' >"$BASE/bad.json"
"$SCRIPT" seal "$BASE/bad.json" "$BASE/bad.enc"
out=$("$SCRIPT" recheck "$BASE/bad.enc" "$BASE/work6" "$BASE/mti" 2>&1)
expect "a file that is not a state stops the run" 1 $?
out=$("$SCRIPT" recheck 2>&1)
expect "missing arguments are refused" 1 $?

if [ "$FAILS" -ne 0 ]; then
    echo "$FAILS test(s) failed"
    exit 1
fi
echo "all run-private tests passed"
