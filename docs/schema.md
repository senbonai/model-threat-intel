# Record schema

A record is one Markdown file at `records/YYYY-MM/<id>.md`. The file opens with a TOML header between two `+++` lines, then a Markdown body with three sections.

```toml
+++
id = "2026-11-27-example-model"
kind = "malicious-model"
title = "A short plain title"
date = 2026-11-27
date_precision = "day"
disclosed = 2026-11-27
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "unknown"
status_checked = 2026-11-27
disputed = false

[[subjects]]
hub = "huggingface"
repo = "owner/name"
revision = ""
files = [{ sha256 = "64 hex digits", name = "model.pkl" }]

[[affected]]
product = "Runner name"
versions = "< 1.0"
fixed = "1.0"
ids = ["CVE-2026-0001"]

[[sources]]
url = "https://example.org/report"
publisher = "Example Labs"
published = 2026-11-27
primary = true
+++

## Summary
Three to five plain sentences. No payload text.

## Sources

## Corrections
```

## Header fields

| Field | Rule |
|---|---|
| `id` | The file name without `.md`. It starts with `date`, then a hyphen, then lowercase letters, digits and hyphens. |
| `kind` | `malicious-model`, `runtime-vulnerability` or `supply-chain-incident`. |
| `title` | One line, 1 to 200 characters. |
| `date` | When the event happened, or when it was first seen. A calendar date that exists. |
| `date_precision` | `day`, `month`, `year` or `unknown`. |
| `disclosed` | The first public disclosure. It cannot come before `date`. |
| `category` | One or more ids from `taxonomy/categories.toml`. At least one must list this record's `kind`. |
| `layer` | `file`, `template`, `runner`, `weights` or `other`. |
| `severity` | `low`, `medium`, `high` or `critical`. What has happened, not how bad it could be. |
| `confidence` | `A` (primary source, vendor or victim), `B` (research firm or mainstream press with checkable detail), `C` (second hand only) or `D` (disputed). |
| `real_harm` | `confirmed`, `none-known` or `unknown`. |
| `poc` | `true` for a researcher's proof of concept. A proof of concept cannot have `real_harm = "confirmed"`. |
| `status` | `live`, `disabled`, `removed` or `unknown`, as of `status_checked`. |
| `status_checked` | The last date the status was looked at. |
| `disputed` | `true` when the claim is contested. |

## Tables

- `[[subjects]]` holds a hub repository. A `malicious-model` record needs at least one. A `supply-chain-incident` record needs a subject or an affected product. The `repo` of a Hugging Face subject is written `owner/name`. Each `files` entry has a 64 hex digit `sha256` and a `name`.
- `[[affected]]` holds a product and its versions. A `runtime-vulnerability` record needs at least one. Each `ids` entry is a CVE or GHSA identifier.
- `[[sources]]` holds the public sources. Every record needs at least one. Each `url` starts with `https://` or `http://` and has no spaces. A record with confidence A or B needs at least one source marked `primary = true`.

## Body

- `## Summary` has text in it.
- `## Sources` lists the sources.
- `## Corrections` records every change made after publication, with the date. An empty list is written as "None yet".
- A disputed record, or one with confidence C or D, has a line that starts with `> Warning:` in its body.

## Content guard

The validator refuses a file that contains a code fence, a line that starts like a shell prompt, a dunder name such as `__import__`, a shell phrase such as `curl ` or `base64 -d`, or a base64 run of 80 characters or more that is not plain hex. Hashes pass. The guard keeps records to ids, hashes, counts and citations.

## Limits

A record file may be at most 256 KiB. A file name must be ASCII. Symbolic links are refused inside `records/`.
