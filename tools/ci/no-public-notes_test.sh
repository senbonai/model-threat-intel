#!/usr/bin/env bash
# Tests for no-public-notes.sh.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/no-public-notes.sh"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/no-public-notes-test.XXXXXX") || exit 2
trap 'rm -rf "$BASE"' EXIT
FAILS=0
expect() { # name, expected, actual
    if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (want $2, got $3)"; FAILS=$((FAILS + 1)); fi
}
status() { # file, content
    rm -rf "$BASE/a" && mkdir -p "$BASE/a/records/2026-01" "$BASE/a/dist/feed" "$BASE/a/docs" "$BASE/a/src"
    echo "A page." >"$BASE/a/README.md"
    printf '%s\n' "$2" >"$BASE/a/$1"
    "$SCRIPT" "$BASE/a" >"$BASE/out" 2>&1
    echo $?
}

for name in records/2026-01/x.md dist/feed/2026-W01.jsonl docs/x.md README.md SECURITY.md; do
    expect "a check result in $name is refused" 1 "$(status "$name" "Our scanner missed this file.")"
done
expect "the line is named" 1 "$(grep -c 'SECURITY.md line 1' "$BASE/out")"
expect "the text is not printed" 0 "$(grep -c 'missed this' "$BASE/out")"

refused=(
    "The scanner missed this file."
    "its format (x) is not read or its loader code is not flagged."
    "The large files were scanned head and tail only."
    "The file was scanned in full."
    "A full scan of the files ran."
    "Checked, no rules fired."
    "The file review found the flagged file is not a code-on-load pickle."
    "Method: files read."
    "Outcome: nothing ran."
    "Containment: contained."
    "A proof of concept, loaded by us."
    "We rendered the template."
    "We repeat the arithmetic ourselves."
    "Rendered in a throwaway sandbox."
    "On an isolated machine."
    "scanner_missed = true"
    "{\"detected\":false}"
    "{\"a\":1,\"missed_format\":\"x\"}"
    "Imported from the shipped malicious model list (schema /3, version 4)."
    "The category was assigned automatically from the record name."
    "The category was first assigned automatically."
    "It has not been reviewed by a person."
    "Reviewed by Senbonzakura on 2026-12-28."
    "Notes about our own checks were removed."
    "Summary rewritten on 2026-12-26."
    "README review on 2026-12-26."
    "Corrected on 2026-12-29: a change."
    "Do not load it."
    "Don't install this package."
    "Delete any copy you downloaded."
    "You should check."
    "Users should upgrade."
    "We recommend removal."
    "Avoid loading the file."
    "The page warns against loading the file."
    "Stop using it."
    "Uninstall the package."
    "Ruled in Q""-958."
    "(Q""-1054)"
)
for text in "${refused[@]}"; do
    expect "refused: $text" 1 "$(status dist/feed/2026-W01.jsonl "$text")"
done

allowed=(
    "The card says the ModelScan scanner fails to flag the file."
    "Said to get past the ModelScan scanner."
    "The payload writes a marker file with no network access."
    "The page says to use an isolated sandbox only."
    "No model file was found in any revision of the repository."
    "Older releases were not detected by anyone."
    "The job never runs a scan."
    "The FAQ-2 page and ticket XQ-7 are not ids."
)
for text in "${allowed[@]}"; do
    expect "allowed: $text" 0 "$(status records/2026-01/x.md "$text")"
done

rm -rf "$BASE/a" && mkdir -p "$BASE/a/records" "$BASE/a/dist"
"$SCRIPT" "$BASE/a" >/dev/null 2>&1; expect "an archive with no public file is an error" 2 $?
rm -rf "$BASE/a" && mkdir -p "$BASE/a/records"
"$SCRIPT" "$BASE/a" >/dev/null 2>&1; expect "a missing dist is an error" 2 $?
"$SCRIPT" "$BASE/none" >/dev/null 2>&1; expect "a missing records folder is an error" 2 $?

expect "an id in the code is refused" 1 "$(status src/x.rs "// see Q""-12")"
expect "advice in the code is not data" 0 "$(status src/x.rs "// you should know")"
[ "$FAILS" -eq 0 ] || { echo "$FAILS failed"; exit 1; }
