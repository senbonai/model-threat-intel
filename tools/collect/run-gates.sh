#!/usr/bin/env bash
# Runs the gates a day's collect or recheck must pass, from the repository root, stopping at the
# first that fails. A failed gate must not lose what the run wrote, so it is saved,
# with the gate report, for the workflow to keep as an artifact. Nothing is committed, so nothing can be merged from a failed run.
#
# Usage: run-gates.sh <collect|recheck> <keep-dir> [report file...]
set -uo pipefail

if [ $# -lt 2 ] || { [ "$1" != collect ] && [ "$1" != recheck ]; }; then
    echo "usage: run-gates.sh <collect|recheck> <keep-dir> [report file...]" >&2
    exit 2
fi
run=$1
keep=$2
shift 2

log=$(mktemp) || { echo "::error::no temporary file for the gate report"; exit 1; }
trap 'rm -f "$log"' EXIT
failed=""

gate() {
    [ -n "$failed" ] && return 0
    echo "gate: $*" | tee -a "$log"
    timeout "${GATE_TIMEOUT:-900}" "$@" 2>&1 | tee -a "$log"
    local code=${PIPESTATUS[0]}
    if [ "$code" -ne 0 ]; then
        failed="$* (exit $code)"
        [ "$code" -eq 124 ] && failed="$* (did not finish in time)"
    fi
}

gate target/release/mti validate
gate target/release/mti build --check
gate tools/ci/no-public-notes.sh .
if [ "$run" = collect ]; then
    gate cargo fmt --all -- --check
    gate cargo clippy --locked --all-targets -- -D warnings
    gate cargo test --locked
    gate tools/infra-gate/check.sh --hashed --tree
    if verified=$(cat tools/ci/verified-head 2>/dev/null); then
        gate tools/infra-gate/check.sh --hashed --history-since "$verified"
    elif [ -z "$failed" ]; then
        failed="reading tools/ci/verified-head"
        echo "gate: $failed" | tee -a "$log"
    fi
else
    gate tools/infra-gate/check.sh --hashed --tree
fi

[ -z "$failed" ] && exit 0

saved=yes
mkdir -p "$keep" || saved=no
cp "$log" "$keep/gate-report.txt" || saved=no
# Its own output is left out: this step reports the failed gate itself.
env -u GITHUB_OUTPUT "$(dirname "$0")/keep-work.sh" "$keep" HEAD "$@" || saved=no
if [ "$saved" = no ]; then
    echo "::error::The gate failed: $failed. What the run wrote could not be saved in full."
    exit 1
fi
if [ -n "${GITHUB_OUTPUT:-}" ]; then
    echo "gate_failed=true" >> "$GITHUB_OUTPUT"
fi
echo "::error::The gate failed: $failed. Nothing was committed or merged. The files the run wrote are in batch.patch in this run's artifact, beside gate-report.txt; apply them to dev with: git apply batch.patch"
exit 1
