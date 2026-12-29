#!/usr/bin/env bash
# Tests for held-batches.sh, open-batches.sh, status-unchanged.sh, redraw.sh,
# tools/ci/outputs-due.sh and the commit hook, against scratch repositories and a
# stand in for gh.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/batches-test.XXXXXX") || exit 2
trap 'rm -rf "$BASE"' EXIT
FAILS=0
expect() { # name, expected, actual
    if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (want $2, got $3)"; FAILS=$((FAILS + 1)); fi
}
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.com
unset GITHUB_OUTPUT GITHUB_RUN_ID GITHUB_RUN_ATTEMPT
there() { [ -e "$1" ] && echo yes || echo no; }

mkdir -p "$BASE/bin"
printf '%s\n' '#!/usr/bin/env bash' \
    'echo "$*" >>"$GH_LOG"' \
    'case "$1 $2" in' \
    '"pr list") printf "%s\n" "${GH_LIST:-}" ;;' \
    '"pr create") [ -z "${GH_REFUSE:-}" ] || exit 1; echo "https://example.invalid/pull/$(grep -c "^pr create" "$GH_LOG")" ;;' \
    'esac' >"$BASE/bin/gh"
chmod +x "$BASE/bin/gh"
export PATH="$BASE/bin:$PATH" GH_LOG="$BASE/gh.log"

# A clone of a bare origin with one record on dev.
repo() { # name
    git init -q --bare -b dev "$BASE/$1.git"
    git clone -q "$BASE/$1.git" "$BASE/$1" 2>/dev/null
    cd "$BASE/$1" || exit 2
    git switch -q -c dev 2>/dev/null || true
    mkdir -p records/2026-12 dist
    printf 'status = "live"\nstatus_checked = 2026-12-01\n' >records/2026-12/old.md
    echo built >dist/index
    git add records dist
    git commit -q -m start
    git push -q origin dev
}
on_origin() { # repo, branch prefix
    local ref
    ref=$(git -C "$BASE/$1.git" for-each-ref --format='%(refname:short)' "refs/heads/$2*" | head -n 1)
    [ -n "$ref" ] && git -C "$BASE/$1.git" show --name-only --format= "$ref" | tr '\n' ' ' | sed 's/ $//'
}

# open-batches.sh splits a run into a clean batch and a held one.
repo split
: >"$GH_LOG"
echo new >records/2026-12/clean.md
echo new >records/2026-12/held.md
echo rebuilt >dist/index
printf '{"pull_request":null,"tickets":[{"record_id":"held","pull_request":null}]}\n' >"$BASE/tickets.json"
echo report >"$BASE/report.txt"
GITHUB_OUTPUT="$BASE/out" "$HERE/open-batches.sh" "$BASE/tickets.json" "$BASE/keep" "$BASE/report.txt" >/dev/null
expect "the split succeeds" 0 $?
expect "the clean branch holds only the clean record" records/2026-12/clean.md "$(on_origin split collect/2)"
expect "the held branch holds only the held record" records/2026-12/held.md "$(on_origin split collect/held-)"
expect "the clean batch is named for merging" "merge_url=https://example.invalid/pull/1" "$(grep merge_url "$BASE/out")"
expect "the held ticket links the held pull request" https://example.invalid/pull/2 "$(jq -r '.tickets[0].pull_request' "$BASE/tickets.json")"
expect "only the held batch is labelled" 1 "$(grep -c -- '--add-label needs-operator' "$GH_LOG")"

# held-batches.sh reads the held branch back, and closes a batch that is all on dev.
ref=$(git -C "$BASE/split.git" for-each-ref --format='%(refname:short)' 'refs/heads/collect/held-*')
git switch -q -f dev
: >"$GH_LOG"
GH_LIST="7 $ref" "$HERE/held-batches.sh" "$BASE/held" >/dev/null
expect "reading the held batch succeeds" 0 $?
expect "the held record is copied" yes "$(there "$BASE/held/records/2026-12/held.md")"
expect "a waiting batch stays open" 0 "$(grep -c '^pr close' "$GH_LOG")"
echo new >records/2026-12/held.md
git add records
git commit -q -m landed
git push -q origin dev
GH_LIST="7 $ref" "$HERE/held-batches.sh" "$BASE/held2" >/dev/null
expect "a batch already on dev is closed" 1 "$(grep -c '^pr close 7' "$GH_LOG")"
expect "nothing is copied from it" no "$(there "$BASE/held2/records/2026-12/held.md")"
GH_LIST="" "$HERE/held-batches.sh" "$BASE/held3"
expect "no open batch leaves an empty folder" yes "$(there "$BASE/held3/records")"

# A run that wrote nothing opens nothing; a push or a pull request that fails is a failure.
: >"$GH_LOG"
"$HERE/open-batches.sh" "$BASE/tickets.json" "$BASE/keep" "$BASE/report.txt" >/dev/null
expect "nothing new opens no pull request" "0 0" "$? $(grep -c '^pr create' "$GH_LOG")"
repo refused
echo new >records/2026-12/clean.md
GH_REFUSE=1 "$HERE/open-batches.sh" "$BASE/tickets.json" "$BASE/keep" "$BASE/report.txt" >/dev/null 2>&1
expect "a refused pull request fails the step" 1 $?
repo unpushed
echo new >records/2026-12/clean.md
echo new >records/2026-12/held.md
git remote set-url origin "$BASE/missing.git"
"$HERE/open-batches.sh" "$BASE/tickets.json" "$BASE/keep-unpushed" "$BASE/report.txt" >/dev/null 2>&1
expect "a failed push fails the step" 1 $?
expect "both batches are kept" "yes yes" "$(there "$BASE/keep-unpushed/merge/batch.patch") $(there "$BASE/keep-unpushed/held/batch.patch")"

# status-unchanged.sh
repo status
start=$(git rev-parse HEAD)
sed -i 's/2026-12-01/2026-12-09/' records/2026-12/old.md
git commit -q -am dates
"$HERE/status-unchanged.sh" "$start"
expect "a new check date alone may merge" 0 $?
sed -i 's/"live"/"removed"/' records/2026-12/old.md
git commit -q -am removed
"$HERE/status-unchanged.sh" "$start"
expect "a status change is held" 1 $?
git switch -q -c other "$start"
echo x >records/2026-12/added.md
git add records
git commit -q -m added
"$HERE/status-unchanged.sh" "$start"
expect "an added record is held" 1 $?
"$HERE/status-unchanged.sh" HEAD
expect "no change at all is not a merge" 1 $?

# outputs-due.sh
due() { "$ROOT/tools/ci/outputs-due.sh" "$start"; }
expect "a records only change does not owe the outputs" false "$(due)"
echo rebuilt >dist/index
git commit -q -am built
expect "a change to the outputs does" true "$(due)"
expect "an unknown base does" true "$("$ROOT/tools/ci/outputs-due.sh" 0000000000000000000000000000000000000000)"

# redraw.sh, with a stand in for the binary.
repo redraw
printf '%s\n' '#!/usr/bin/env bash' 'mkdir -p docs; echo "${DRAW:-drawn}" >dist/index; echo "# x" >README.md; echo w >docs/withdrawn.md' >"$BASE/bin/fake-mti"
chmod +x "$BASE/bin/fake-mti"
"$HERE/redraw.sh" "$BASE/bin/fake-mti" >/dev/null
expect "changed outputs are pushed" "0 drawn" "$? $(git -C "$BASE/redraw.git" show dev:dist/index)"
before=$(git -C "$BASE/redraw.git" rev-parse dev)
"$HERE/redraw.sh" "$BASE/bin/fake-mti" >/dev/null
expect "unchanged outputs make no commit" "$before" "$(git -C "$BASE/redraw.git" rev-parse dev)"
printf '#!/bin/sh\nexit 1\n' >"$BASE/redraw.git/hooks/pre-receive"
chmod +x "$BASE/redraw.git/hooks/pre-receive"
DRAW=again "$HERE/redraw.sh" "$BASE/bin/fake-mti" >"$BASE/redraw.log" 2>&1
expect "a push refused three times fails" "1 3" "$? $(grep -c 'did not land' "$BASE/redraw.log")"

# The commit hook refuses unformatted Rust and leaves other commits alone.
repo hook
mkdir -p .githooks tools/infra-gate
cp "$ROOT/.githooks/pre-commit" .githooks/pre-commit
printf '#!/bin/sh\nexit 0\n' >tools/infra-gate/check.sh
printf '%s\n' '#!/usr/bin/env bash' 'echo "$*" >>"$CARGO_LOG"' 'exit "${FMT_EXIT:-0}"' >"$BASE/bin/cargo"
chmod +x tools/infra-gate/check.sh "$BASE/bin/cargo"
export CARGO_LOG="$BASE/cargo.log"
: >"$CARGO_LOG"
echo note >note.txt
git add note.txt
.githooks/pre-commit
expect "a commit with no Rust does not run the formatter" "0 0" "$? $(grep -c fmt "$CARGO_LOG")"
echo 'fn  a(){}' >a.rs
git add a.rs
FMT_EXIT=1 .githooks/pre-commit >/dev/null 2>&1
expect "unformatted Rust is refused" 1 $?
.githooks/pre-commit
expect "formatted Rust is taken" "0 fmt --all -- --check" "$? $(tail -n 1 "$CARGO_LOG")"

# post-tickets.sh, with a stand in for curl.
printf '%s\n' '#!/usr/bin/env bash' \
    'cat >"$CURL_DIR/config"' \
    'echo "$*" >>"$CURL_DIR/args"' \
    'while [ $# -gt 0 ]; do case "$1" in -o) reply=$2 ;; --data-binary) cp "${2#@}" "$CURL_DIR/body.$(ls "$CURL_DIR" | grep -c ^body)" ;; esac; shift; done' \
    'echo "{}" >"$reply"' \
    'printf "%s" "${CURL_CODE:-200}"' >"$BASE/bin/curl"
chmod +x "$BASE/bin/curl"
export CURL_DIR="$BASE/curl"
mkdir -p "$CURL_DIR"
jq -n '{format:"mti-ticket/1", records:["a"], tickets:[range(0;251) | {record_id:"r\(.)"}], drift:[{source:"ghsa"}]}' >"$BASE/many.json"
TICKET_INGEST_TOKEN=sekrit "$HERE/post-tickets.sh" "$BASE/many.json" >"$BASE/post.log" 2>&1
expect "the tickets are sent" 0 $?
expect "in calls of 250" "250 1 1" "$(jq '.tickets|length' "$CURL_DIR/body.0") $(jq '.tickets|length' "$CURL_DIR/body.1") $(jq '.drift|length' "$CURL_DIR/body.1")"
expect "an empty drift list is left out" false "$(jq 'has("drift")' "$CURL_DIR/body.0")"
expect "the token reaches curl on standard input only" "1 0 0" "$(grep -c 'Bearer sekrit' "$CURL_DIR/config") $(grep -c sekrit "$CURL_DIR/args") $(grep -c sekrit "$BASE/post.log")"
CURL_CODE=401 TICKET_INGEST_TOKEN=sekrit "$HERE/post-tickets.sh" "$BASE/many.json" >/dev/null 2>&1
expect "a refusal fails" 1 $?
env -u TICKET_INGEST_TOKEN "$HERE/post-tickets.sh" "$BASE/many.json" >/dev/null 2>&1
expect "tickets with no token fail" 1 $?
echo '{"tickets":[],"drift":[]}' >"$BASE/none.json"
env -u TICKET_INGEST_TOKEN "$HERE/post-tickets.sh" "$BASE/none.json" >/dev/null
expect "no tickets need no token" 0 $?

if [ "$FAILS" -ne 0 ]; then
    echo "$FAILS test(s) failed"
    exit 1
fi
echo "all batch tests passed"
