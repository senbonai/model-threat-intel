#!/usr/bin/env bash
# Opens one GitHub issue for each reopened closed repository in an opened list.
# Usage: open-issues.sh OPENED_JSON
# Reads GITHUB_REPOSITORY and GH_TOKEN from the environment (the Actions job sets both).
# An issue is keyed by its title, which names the repository, so a rerun finds the issue
# that an earlier run opened and skips it. Any failure stops the script with an error.
set -euo pipefail

fail() { echo "error: $*" >&2; exit 1; }

[ "$#" -eq 1 ] || fail "usage: open-issues.sh OPENED_JSON"
opened="$1"
[ -f "$opened" ] || fail "the opened list $opened does not exist"
[ -n "${GITHUB_REPOSITORY:-}" ] || fail "GITHUB_REPOSITORY is not set"
command -v gh >/dev/null || fail "gh is not installed"
command -v jq >/dev/null || fail "jq is not installed"

format=$(jq -r '.format // empty' "$opened") || fail "the opened list $opened is not valid JSON"
[ "$format" = "mti-recheck-opened/1" ] || fail "the opened list $opened has format '$format', expected mti-recheck-opened/1"

label="closed-recheck"
gh label create "$label" --repo "$GITHUB_REPOSITORY" --color 0E8A16 \
  --description "A closed repository that has reopened" --force >/dev/null \
  || fail "could not create the label $label in $GITHUB_REPOSITORY"

# One page holds every issue with the label. A full page could hide an earlier issue, so stop.
existing=$(gh issue list --repo "$GITHUB_REPOSITORY" --label "$label" --state all --limit 1000 --json title) \
  || fail "could not list the $label issues in $GITHUB_REPOSITORY"
count=$(jq 'length' <<< "$existing")
[ "$count" -lt 1000 ] || fail "$GITHUB_REPOSITORY has 1000 or more $label issues; the duplicate check would be incomplete"

body_dir=$(mktemp -d "${TMPDIR:-/tmp}/closed-issues.XXXXXX") || fail "could not make a scratch folder"
trap 'rm -rf "$body_dir"' EXIT

created=0
skipped=0
while IFS= read -r row; do
  repo=$(jq -r '.repo' <<< "$row")
  title="Reopened closed repository: $repo"
  if jq -e --arg t "$title" 'any(.[]; .title == $t)' <<< "$existing" >/dev/null; then
    skipped=$((skipped + 1))
    continue
  fi
  body="$body_dir/body.md"
  {
    echo "The daily check found this closed Hugging Face repository open again. It is waiting for a scan."
    echo
    echo "- Repository: $repo"
    echo "- Why it was closed: $(jq -r '.reason_closed' <<< "$row")"
    echo "- First found closed: $(jq -r '.first_closed' <<< "$row")"
    echo "- Found open: $(jq -r '.opened_on' <<< "$row")"
    echo "- Archive categories: $(jq -r '.categories | join(", ")' <<< "$row")"
  } > "$body"
  gh issue create --repo "$GITHUB_REPOSITORY" --title "$title" --body-file "$body" --label "$label" >/dev/null \
    || fail "could not open the issue for $repo"
  created=$((created + 1))
done < <(jq -c '.opened[]' "$opened")

echo "reopened repositories: $((created + skipped)); issues opened: $created; already open: $skipped"
