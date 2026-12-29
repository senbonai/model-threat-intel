#!/usr/bin/env bash
# Fails if a public file holds what is kept privately (our check results and review notes),
# an internal decision id, wording about our own process, or advice to the reader.
#
# Usage: no-public-notes.sh [archive-root]
set -euo pipefail

root=${1:-.}
[ -d "$root/records" ] || { echo "error: $root/records is not a folder" >&2; exit 2; }
[ -d "$root/dist" ] || { echo "error: $root/dist is not a folder" >&2; exit 2; }

work=$(mktemp -d "${TMPDIR:-/tmp}/no-public-notes.XXXXXX")
trap 'rm -rf "$work"' EXIT

collect() { # list file, paths under the root
    local list=$1 part
    shift
    for part in "$@"; do
        if [ -e "$root/$part" ]; then
            find "$root/$part" -type f
        fi
    done | LC_ALL=C sort >"$list"
}

# Data and pages a reader sees.
collect "$work/public" records dist docs examples taxonomy README.md SECURITY.md
# Internal ids must not appear in the code either. The tests of these checks plant them.
collect "$work/all" records dist docs examples taxonomy README.md SECURITY.md src tests .github tools/collect tools/closed-recheck
[ -s "$work/public" ] || { echo "error: $root holds no public file" >&2; exit 2; }

cat >"$work/notes" <<'PATTERNS'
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
schema /[0-9]
assigned (first )?automatically
first assigned automatically
(been )?reviewed by a person
reviewed by senbonzakura
about our (own )?checks
imported from the shipped
summary rewritten
readme review on
file review
corrected on [0-9]{4}
PATTERNS

cat >"$work/advice" <<'PATTERNS'
(do not|don't|never) (load|open|install|use|run|download)([^a-z]|$)
delete (any|the|your) (copy|copies|file|package|model)
you should
users should
we (recommend|advise)
avoid (loading|installing|using|downloading)
warns against (loading|installing|using)
stop using
uninstall (it|this|the)
PATTERNS

cat >"$work/ids" <<'PATTERNS'
(^|[^A-Za-z0-9_])Q-[0-9]+([^A-Za-z0-9_]|$)
PATTERNS

found=0
scan() { # file list, pattern file, what a hit is
    local file hits line
    while IFS= read -r file; do
        hits=$(grep -niE -f "$2" "$file" || [ $? -eq 1 ])
        [ -z "$hits" ] && continue
        found=1
        # The line is named and the text is not printed, so the log does not publish it.
        cut -d: -f1 <<<"$hits" | while IFS= read -r line; do
            echo "error: ${file#"$root/"} line $line holds $3" >&2
        done
    done <"$1"
}
scan "$work/public" "$work/notes" "a check result, review note or process note"
scan "$work/public" "$work/advice" "advice to the reader"
scan "$work/all" "$work/ids" "an internal decision id"

if [ "$found" -ne 0 ]; then
    exit 1
fi
echo "no private note, process text, advice or internal id in $(wc -l <"$work/all" | tr -d ' ') public files"
