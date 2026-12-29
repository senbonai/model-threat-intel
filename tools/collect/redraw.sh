#!/usr/bin/env bash
# Rebuilds the generated files on the newest dev and pushes them when they changed.
# A push that loses a race starts again from the new dev. Run from the repository root.
#
# Usage: redraw.sh <mti-binary>
set -euo pipefail

if [ $# -ne 1 ]; then
    echo "usage: redraw.sh <mti-binary>" >&2
    exit 2
fi
mti=$1
git config user.name "senbon-intel-bot"
git config user.email "intel-bot@senbon.dev"

for attempt in 1 2 3; do
    timeout 60 git fetch -q origin dev
    git switch -q --detach origin/dev
    "$mti" build
    git add README.md dist docs/withdrawn.md
    if git diff --cached --quiet; then
        echo "The generated files did not change."
        exit 0
    fi
    git commit -q -m "Rebuild the generated files for $(date -u +%F)" \
        -m "The generated files, the calendar and the headline numbers follow the records on dev and the current day. No record is changed by this commit."
    if timeout 120 git push -q origin HEAD:dev; then
        exit 0
    fi
    echo "The push of attempt $attempt did not land."
done
echo "::error::The rebuilt files could not be pushed to dev in three attempts."
exit 1
