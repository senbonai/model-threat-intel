# Collector tickets

Every collector run writes a ticket file, `tickets.json`. The workflow prints it in the job
summary and puts it in the pull request body. The site's admin console will read the same
file later, so the format below is fixed. A change to it bumps the `format` value.

## Format

```json
{
  "format": "mti-ticket/1",
  "run_date": "2026-12-25",
  "since": "2026-12-11",
  "auto_merge": false,
  "pull_request": "https://github.com/senbonai/model-threat-intel/pull/12",
  "records": ["2026-12-06-github-com-advisories-ghsa-p9cj-vqc4-6qf6"],
  "drift": [],
  "tickets": [
    {
      "record_id": "2026-12-01-osv-dev-vulnerability-ghsa-zzzz-zzzz-zzzz",
      "pull_request": "https://github.com/senbonai/model-threat-intel/pull/12",
      "title": "Remote code execution in the server",
      "grade": "C",
      "kind": "runtime-vulnerability",
      "reason": "grade C is below B",
      "reasons": ["grade C is below B"],
      "severity": "medium",
      "status": "needs-operator"
    }
  ]
}
```

| Field | Meaning |
|---|---|
| `format` | Always `mti-ticket/1` for this layout. |
| `run_date` | The UTC day the run happened. |
| `since` | The earliest publication date the run looked at. |
| `auto_merge` | `true` only when the batch may merge without a person. |
| `pull_request` | The URL of the day's pull request, or `null` if none was opened. |
| `records` | The record ids written in this batch. |
| `tickets` | One entry per held record. Empty when every record may merge. |
| `drift` | One entry per quarantined source. Empty when every source matched its contract. |
| `record_id` | The record's id, which is also its file name without `.md`. |
| `grade` | `A`, `B` or `C`, from the source's own metadata. |
| `kind` | `malicious-model`, `runtime-vulnerability` or `supply-chain-incident`. |
| `reason` | The reasons joined with `; `, for a person to read. |
| `reasons` | Each reason as its own string. Use this one in code. |
| `severity` | `high` when a dispute, a repository conflict or a malicious model is involved, otherwise `medium`. |
| `status` | Always `needs-operator` for a ticket. |

## Reasons

The reason strings are fixed text, so a consumer can match on them:

- `grade C is below B`
- `no primary source backs it`
- `a source disputes it`
- `an existing record names the same repository`
- `the source does not say whether it is a proof of concept`
- `the category is not known to the taxonomy`

## Relation to the merge

A batch merges only when `auto_merge` is `true`. A held record stays in the batch's pull
request, so a person can read it there. The pull request carries the `needs-operator` label
when any ticket exists, and the ticket records the pull request URL once it is open.

## Drift

A source whose answer no longer matches its contract is quarantined for the run. Its items
are left out, the other sources carry on, and the run exits with code 3. A source is
quarantined when its answer is not in the expected form at all, or when more than 5 percent
of its items fail the contract. Its drift entry names the source, the first field that did not
match and the expected shape:

```json
{
  "kind": "drift",
  "source": "ghsa",
  "name": "GitHub security advisories",
  "field": "ghsa_id",
  "reason": "a JSON list of advisories, each with ghsa_id, html_url and summary; an item is not in the expected form: missing field `ghsa_id`",
  "severity": "high",
  "status": "needs-operator"
}
```

The `drift` key was added without a change to `format`, so existing readers keep working.
