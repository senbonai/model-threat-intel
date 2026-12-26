#!/usr/bin/env bash
# Pushes the closed-repository state commit to dev. A refused push is tried again on
# top of the newer dev, a bounded number of times. If the commit still cannot be
# pushed it is saved, with the state files, for the workflow to keep as an artifact.
#
# Usage: push-state.sh <keep-dir>
set -uo pipefail

if [ $# -ne 1 ]; then
    echo "usage: push-state.sh <keep-dir>" >&2
    exit 2
fi
keep=$1
attempts=${PUSH_ATTEMPTS:-3}
limit=${PUSH_TIMEOUT:-120}

reason="no attempt was made"
for ((n = 1; n <= attempts; n++)); do
    timeout "$limit" git push origin HEAD:dev && exit 0
    reason="the push failed $n times"
    [ "$n" -eq "$attempts" ] && break
    echo "The push failed; fetching dev to try again."
    if ! timeout "$limit" git fetch origin dev; then
        continue
    fi
    if ! timeout "$limit" git rebase origin/dev; then
        git rebase --abort || echo "::warning::the rebase could not be undone"
        reason="the state conflicts with a newer commit on dev"
        break
    fi
done

saved=yes
mkdir -p "$keep" || saved=no
git format-patch -1 --stdout HEAD > "$keep/state.patch" || saved=no
cp -r state "$keep/" || saved=no
if [ "$saved" = no ]; then
    echo "::error::The state could not be pushed ($reason), nor saved in full."
    exit 1
fi
if [ -n "${GITHUB_OUTPUT:-}" ]; then
    echo "unpushed=true" >> "$GITHUB_OUTPUT"
fi
echo "::error::The state could not be pushed to dev ($reason). It is in this run's artifact, as state.patch (git am state.patch) and as the state files."
exit 1
