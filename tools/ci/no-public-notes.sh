#!/usr/bin/env bash
# Fails if our check results or review notes appear in a public file. They are
# kept privately (Q-1373, Q-1375).
#
# Usage: no-public-notes.sh [archive-root]
set -euo pipefail

root=${1:-.}
[ -d "$root/records" ] || { echo "error: $root/records is not a folder" >&2; exit 2; }
[ -d "$root/dist" ] || { echo "error: $root/dist is not a folder" >&2; exit 2; }

work=$(mktemp -d "${TMPDIR:-/tmp}/no-public-notes.XXXXXX")
trap 'rm -rf "$work"' EXIT
for part in records dist docs examples taxonomy README.md SECURITY.md; do
    if [ -e "$root/$part" ]; then
        find "$root/$part" -type f
    fi
done | LC_ALL=C sort >"$work/files"
[ -s "$work/files" ] || { echo "error: $root holds no public file" >&2; exit 2; }

cat >"$work/patterns" <<'PATTERNS'
(our|the) (own )?scanner (missed|misses|did not|does not|could not|cannot|caught|flags)
is not read or its loader code
scanned head and tail
scanned in full
full scan of
no rules fired
flagged file is not a code-on-load pickle
(Method|Outcome|Containment):
loaded by us
we (loaded|rendered|tried|repeat)
ourselves
throwaway (sandbox|virtual)
on an isolated machine
(^|[{,"])[[:space:]]*"?(scanner_missed|scanner_gap|missed_format|not_detected|detected)"?[[:space:]]*[:=]
PATTERNS

found=0
while IFS= read -r file; do
    hits=$(grep -niE -f "$work/patterns" "$file" || [ $? -eq 1 ])
    [ -z "$hits" ] && continue
    found=1
    # The line is named and the text is not printed, so the log does not publish it.
    cut -d: -f1 <<<"$hits" | while IFS= read -r line; do
        echo "error: ${file#"$root/"} line $line holds a check result or review note" >&2
    done
done <"$work/files"

if [ "$found" -ne 0 ]; then
    exit 1
fi
echo "no check result or review note in $(wc -l <"$work/files" | tr -d ' ') public files"
