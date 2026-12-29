#!/usr/bin/env bash
# Checks that no scheduled job can lose what it wrote: every step that does work has a
# time limit, the limits leave time to upload before the job is cut off, and each job ends
# by keeping whatever an unfinished run left.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
FLOWS="$HERE/../../.github/workflows"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/workflows-test.XXXXXX") || exit 2
trap 'rm -rf "$BASE"' EXIT
FAILS=0
expect() { # name, expected, actual
    if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (want $2, got $3)"; FAILS=$((FAILS + 1)); fi
}
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.com
unset GITHUB_OUTPUT
there() { [ -e "$1" ] && echo yes || echo no; }

# Per job: its name, its limit, and the sum of its step limits.
limits() {
    awk '
        /^jobs:/ { injobs = 1; next }
        injobs && /^  [a-z-]+:$/ { job = $1; sub(":", "", job); order[++n] = job }
        injobs && /^    uses:/ { called[job] = 1 }
        injobs && /^    timeout-minutes:/ { cap[job] = $2 }
        injobs && /^        timeout-minutes:/ { sum[job] += $2 }
        END { for (i = 1; i <= n; i++) if (!called[order[i]]) print order[i], cap[order[i]] + 0, sum[order[i]] + 0 }
    ' "$1"
}
# The named step of a workflow has its own time limit, in every job that has the step.
limited() { # file, step name
    awk -v want="      - name: $2" '
        $0 == want { inside = 1; seen++; next }
        inside && /^      - / { inside = 0 }
        inside && /^        timeout-minutes:/ { found++; inside = 0 }
        END { exit !(seen > 0 && seen == found) }
    ' "$1"
}
for file in collect.yml closed-recheck.yml calendar.yml; do
    while read -r job cap sum; do
        expect "$file $job leaves five minutes to upload" yes "$([ "$sum" -gt 0 ] && [ $((sum + 5)) -le "$cap" ] && echo yes || echo no)"
    done < <(limits "$FLOWS/$file")
done
for step in "Build the collector" "Collect candidates" "Gates" "Open the pull requests" \
    "Merge the records the policy allows" "Recheck sources and model repositories" \
    "Open the pull request when something changed" "Merge a recheck that found no status change" \
    "Read what the open batches hold" "Send the tickets" "Open the private store" "Store the private halves"; do
    limited "$FLOWS/collect.yml" "$step"; expect "collect.yml: $step has a limit" 0 $?
done
for step in "Build the collector" "Check the closed repositories" \
    "Commit the state back to dev"; do
    limited "$FLOWS/closed-recheck.yml" "$step"; expect "closed-recheck.yml: $step has a limit" 0 $?
done

count() { grep -cF -- "$2" "$FLOWS/$1"; }
expect "both collect.yml jobs keep unfinished work" 2 "$(count collect.yml 'tools/collect/keep-work.sh "$RUNNER_TEMP/unfinished" origin/dev')"
expect "both upload it" 2 "$(count collect.yml "if: always() && steps.keep.outputs.kept == 'true'")"
expect "the collect artifact has its name" 1 "$(count collect.yml 'name: unfinished-batch')"
expect "the recheck artifact has its name" 1 "$(count collect.yml 'name: unfinished-recheck')"
expect "they run after a failure or a cancel" 2 "$(count collect.yml '(failure() || cancelled()) &&')"
expect "the ticket token reaches only the step that sends tickets" 1 "$(count collect.yml 'secrets.TICKET_INGEST_TOKEN')"
expect "the store token reaches only the store steps and the check that it is set" 3 "$(count collect.yml 'secrets.PRIVATE_STORE_TOKEN')"
expect "a dry run opens no pull request and sends no ticket" 2 "$(count collect.yml "inputs.mode != 'dry-run'")"
expect "the recheck merges only an unchanged status" 1 "$(count collect.yml 'tools/collect/status-unchanged.sh origin/dev')"
expect "a merge by the collector is followed by a rebuild" 1 "$(count collect.yml 'uses: ./.github/workflows/calendar.yml')"
expect "no generated file is committed by a bot pull request" 0 "$(grep -cE 'git add .*(dist|README)' "$FLOWS/collect.yml" "$HERE/open-batches.sh" | awk -F: '{ n += $2 } END { print n + 0 }')"
expect "closed-recheck runs the private wrapper" 1 "$(count closed-recheck.yml 'tools/closed-recheck/run-private.sh recheck state/closed.enc')"
expect "closed-recheck never opens issues" 0 "$(grep -cE 'gh issue|issues: write|open-issues' "$FLOWS/closed-recheck.yml")"
expect "closed-recheck uploads only sealed files" 2 "$(grep -cE 'path: \$\{\{ runner\.temp \}\}/(unpushed|recheck/run\.log\.enc)$' "$FLOWS/closed-recheck.yml")"
expect "the state goes through the retrying push" 1 "$(count closed-recheck.yml 'tools/closed-recheck/push-state.sh "$RUNNER_TEMP/unpushed"')"
expect "an unpushed state is uploaded" 1 "$(count closed-recheck.yml "if: failure() && steps.push.outputs.unpushed == 'true'")"
expect "no workflow pushes to dev itself" 0 "$(grep -c 'git push' "$FLOWS/closed-recheck.yml")"

if [ "$FAILS" -ne 0 ]; then
    echo "$FAILS test(s) failed"
    exit 1
fi
echo "all workflows tests passed"
