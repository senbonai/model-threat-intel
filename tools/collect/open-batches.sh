#!/usr/bin/env bash
# Splits what a collect run wrote into the records that may merge and the records it
# holds, and opens a pull request for each. Only record files are committed; the
# generated files are rebuilt after a merge. Run from the repository root.
#
# Usage: open-batches.sh <tickets.json> <keep-dir> <report>
set -euo pipefail

if [ $# -ne 3 ]; then
    echo "usage: open-batches.sh <tickets.json> <keep-dir> <report>" >&2
    exit 2
fi
tickets=$1
keep=$2
report=$3
here=$(cd "$(dirname "$0")" && pwd)
output=${GITHUB_OUTPUT:-/dev/null}
base=$(git rev-parse HEAD)
day=$(date -u +%F)
stamp="$day-${GITHUB_RUN_ID:-0}-${GITHUB_RUN_ATTEMPT:-0}"

held_ids=$(jq -r '.tickets[].record_id' "$tickets")
changed=$({
    git diff --name-only -- records
    git ls-files --others --exclude-standard -- records
} | sort -u)

merge=()
held=()
while read -r file; do
    [ -z "$file" ] && continue
    if printf '%s\n' "$held_ids" | grep -qxF -- "$(basename "$file" .md)"; then
        held+=("$file")
    else
        merge+=("$file")
    fi
done <<<"$changed"

if [ $((${#merge[@]} + ${#held[@]})) -eq 0 ]; then
    echo "No new candidates today."
    exit 0
fi

git config user.name "senbon-intel-bot"
git config user.email "intel-bot@senbon.dev"

# deliver <kind> <branch> <title> <message> <file...>; sets $url.
deliver() {
    local kind=$1 branch=$2 title=$3 message=$4
    shift 4
    git switch -q -c "$branch" "$base" || return 1
    git add -- "$@" || return 1
    git commit -q -m "$title" -m "$message" || return 1
    "$here/push-batch.sh" "$branch" "$keep/$kind" "$report" "$tickets" || return 1
    local body
    body=$(mktemp) || return 1
    {
        echo "$message"
        echo
        echo '```'
        head -c 50000 "$report"
        echo
        echo '```'
    } >"$body"
    url=$(timeout 60 gh pr create --base dev --head "$branch" --title "$title" --body-file "$body") || return 1
    rm -f "$body"
}

failed=0
merge_url=""
held_url=""
if [ "${#merge[@]}" -gt 0 ]; then
    if deliver merge "collect/$stamp" "Collect candidate records for $day" \
        "Records that pass the merge policy. Each cites its sources. The generated files are rebuilt after the merge." \
        "${merge[@]}"; then
        merge_url=$url
    else
        failed=1
    fi
fi
if [ "${#held[@]}" -gt 0 ]; then
    if deliver held "collect/held-$stamp" "Hold candidate records for $day" \
        "Records the merge policy holds. Each has a ticket that says why. Later runs skip a record while it is held here." \
        "${held[@]}"; then
        held_url=$url
        timeout 60 gh label create needs-operator --color B60205 --description "A person must decide before this lands" --force
        timeout 60 gh pr edit "$held_url" --add-label needs-operator
    else
        failed=1
    fi
fi

linked=$(mktemp)
jq --arg batch "${held_url:-$merge_url}" --arg held "$held_url" '
    .pull_request = (if $batch == "" then null else $batch end)
    | .tickets |= map(.pull_request = (if $held == "" then null else $held end))
' "$tickets" >"$linked"
mv "$linked" "$tickets"

{
    echo "merge_url=$merge_url"
    echo "url=${held_url:-$merge_url}"
} >>"$output"
exit "$failed"
