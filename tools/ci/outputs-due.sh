#!/usr/bin/env bash
# Says whether the change since <base> has to carry up to date generated files.
# Prints "false" for a change that touches records and nothing the files are built
# from or written to: the rebuild after the merge writes them. Otherwise "true".
#
# Usage: outputs-due.sh <base>
set -euo pipefail

if [ $# -ne 1 ]; then
    echo "usage: outputs-due.sh <base>" >&2
    exit 2
fi
if ! changed=$(git diff --name-only "$1...HEAD" 2>/dev/null); then
    echo true
elif printf '%s\n' "$changed" | grep -q '^records/' &&
    ! printf '%s\n' "$changed" | grep -qE '^(dist/|src/|taxonomy/|assets/|README[.]md$|Cargo[.](toml|lock)$)'; then
    echo false
else
    echo true
fi
