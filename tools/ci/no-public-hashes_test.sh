#!/usr/bin/env bash
# Tests for no-public-hashes.sh.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/no-public-hashes.sh"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/no-public-hashes-test.XXXXXX") || exit 2
trap 'rm -rf "$BASE"' EXIT
FAILS=0
expect() { # name, expected, actual
    if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (want $2, got $3)"; FAILS=$((FAILS + 1)); fi
}
hex() { printf "%${1}s" '' | tr ' ' a; }
status() { # file under dist, content
    rm -rf "$BASE/a" && mkdir -p "$BASE/a/dist/feed"
    printf '%s\n' "$2" >"$BASE/a/dist/$1"
    "$SCRIPT" "$BASE/a" >"$BASE/out" 2>&1
    echo $?
}

for name in stix.json feed.atom feed-recent.json index.json sources.txt feed/2026-W01.jsonl; do
    expect "a sha256 in $name is refused" 1 "$(status "$name" "x $(hex 64) y")"
done
expect "the line is named" 1 "$(grep -c 'dist/feed/2026-W01.jsonl line 1' "$BASE/out")"
expect "the hash is not printed" 0 "$(grep -c "$(hex 64)" "$BASE/out")"
expect "a sha512 is refused" 1 "$(status stix.json "$(hex 128)")"
expect "a sha256 inside an address is refused" 1 "$(status sources.txt "https://example.org/$(hex 64)")"
expect "a bare md5 is refused" 1 "$(status stix.json "md5 $(hex 32)")"
expect "a bare sha1 is refused" 1 "$(status stix.json "sha1 $(hex 40)")"
expect "a partition checksum in the index is allowed" 0 "$(status index.json "      \"sha256\": \"$(hex 64)\",")"
expect "the same line elsewhere is refused" 1 "$(status stix.json "      \"sha256\": \"$(hex 64)\",")"
expect "a commit address is allowed" 0 "$(status sources.txt "https://example.org/commit/$(hex 40)")"
expect "a revision is allowed" 0 "$(status feed/2026-W01.jsonl "{\"revision\":\"$(hex 40)\"}")"
expect "a long name that is no hash length is allowed" 0 "$(status sources.txt "owner/$(hex 37)")"

rm -rf "$BASE/a" && mkdir -p "$BASE/a/dist"
"$SCRIPT" "$BASE/a" >/dev/null 2>&1; expect "an empty dist is an error" 2 $?
"$SCRIPT" "$BASE/none" >/dev/null 2>&1; expect "a missing dist is an error" 2 $?

[ "$FAILS" -eq 0 ] || { echo "$FAILS failed"; exit 1; }
