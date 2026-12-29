#!/usr/bin/env bash
# Sends a run's tickets to the ticket ingest route. The token comes from
# TICKET_INGEST_TOKEN and is handed to curl on standard input, so it is never in a
# command line or a log.
#
# Usage: post-tickets.sh <tickets.json>
set -euo pipefail

if [ $# -ne 1 ]; then
    echo "usage: post-tickets.sh <tickets.json>" >&2
    exit 2
fi
tickets=$1
url=${TICKET_INGEST_URL:-https://api.senbon.dev/admin/v1/tickets/ingest}

count=$(jq '(.tickets | length) + (.drift | length)' "$tickets")
if [ "$count" -eq 0 ]; then
    echo "No tickets to send."
    exit 0
fi
if [ -z "${TICKET_INGEST_TOKEN:-}" ]; then
    echo "::error::There are $count tickets to send and the TICKET_INGEST_TOKEN secret is not set."
    exit 1
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The route takes 250 entries a call. An empty drift list is left out.
jq -c '. as $doc
    | [(.tickets[] | {t: .}), (.drift[] | {d: .})] as $all
    | range(0; $all | length; 250) as $from
    | $all[$from:$from + 250] as $part
    | $doc + {records: [], tickets: [$part[] | .t // empty], drift: [$part[] | .d // empty]}
    | if .drift == [] then del(.drift) else . end' "$tickets" >"$work/batches"

while read -r batch; do
    printf '%s' "$batch" >"$work/body"
    code=$(printf 'header = "Authorization: Bearer %s"\n' "$TICKET_INGEST_TOKEN" |
        curl -sS --config - --max-time 30 --retry 2 -o "$work/reply" -w '%{http_code}' \
            -H 'Content-Type: application/json' --data-binary "@$work/body" "$url") || code="no answer"
    if [ "$code" != 200 ]; then
        echo "::error::The tickets were not taken ($code). $(head -c 300 "$work/reply" 2>/dev/null || true)"
        exit 1
    fi
    echo "Tickets sent: $(head -c 300 "$work/reply")"
done <"$work/batches"
