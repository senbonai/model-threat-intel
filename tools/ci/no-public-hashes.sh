#!/usr/bin/env bash
# Fails if a file hash appears in a published file under dist/. File hashes are
# offered in the account tier only (Q-1359).
#
# Not file hashes, so allowed: the checksums dist/index.json gives for our own
# download files, a repository revision, and a commit or page id inside a web address.
#
# Usage: no-public-hashes.sh [archive-root]
set -euo pipefail

root=${1:-.}
[ -d "$root/dist" ] || { echo "error: $root/dist is not a folder" >&2; exit 2; }

work=$(mktemp -d "${TMPDIR:-/tmp}/no-public-hashes.XXXXXX")
trap 'rm -rf "$work"' EXIT
find "$root/dist" -type f | LC_ALL=C sort >"$work/files"
[ -s "$work/files" ] || { echo "error: $root/dist holds no file" >&2; exit 2; }

found=0
while IFS= read -r file; do
    name=${file#"$root/"}
    if [ "$name" = dist/index.json ]; then
        sed -E 's/^([[:space:]]*"sha256": )"[0-9a-f]{64}"/\1""/' "$file" >"$work/text"
    else
        cp "$file" "$work/text"
    fi
    # A run of 64 or more hex digits is refused wherever it is, addresses included.
    {
        grep -noE '[0-9a-fA-F]{64,}' "$work/text" || [ $? -eq 1 ]
        sed -E -e "s#https?://[^\"' ;<>]+##g" -e 's/"revision":"[0-9a-fA-F]{40}"/""/g' "$work/text" |
            { grep -noE '[0-9a-fA-F]{32,}' || [ $? -eq 1 ]; } |
            awk -F: 'length($2) == 32 || length($2) == 40 || length($2) == 56'
    } >"$work/hits"
    if [ -s "$work/hits" ]; then
        found=1
        # The line is named and the hash is not printed, so the log does not publish it.
        cut -d: -f1 "$work/hits" | sort -un | while IFS= read -r line; do
            echo "error: $name line $line holds a file hash" >&2
        done
    fi
done <"$work/files"

if [ "$found" -ne 0 ]; then
    exit 1
fi
echo "no file hash in $(wc -l <"$work/files" | tr -d ' ') published files"
