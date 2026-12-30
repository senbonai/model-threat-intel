# Record schema

A record is one Markdown file at `records/YYYY-MM/<id>.md`: a TOML header between two `+++` lines, then the list of sources. This page describes schema 5.

Every file is written by the `mti` generator. Don't edit a record by hand: `mti validate` refuses a file that differs from what the generator writes. The wording of titles and public lines comes from templates, and `taxonomy/overrides.toml` holds the few that a template can't produce. After changing either, run `mti regenerate`.

```toml
+++
schema_version = 5
id = "2026-11-27-owner-name"
aliases = ["2026-11-27-an-earlier-id"]
kind = "malicious-model"
title = "Pickle code execution proof of concept: owner/name"
public_line = "Proof of concept, said to run code when the file is loaded."
date = 2026-11-27
date_precision = "day"
disclosed = 2026-11-27
added = 2026-11-28
detected_at = 2026-11-28T09:00:00Z
modified_at = 2026-11-28T09:00:00Z
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-11-28
disputed = false
found_by = "owner"
source_type = "researcher-report"
model_name = "name"
format = ["pickle"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from owner/name."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "owner/name"

[[sources]]
url = "https://example.org/report"
publisher = "Example Labs"
published = 2026-11-27
primary = true
+++

## Sources

- Example Labs, 2026-11-27: https://example.org/report
```

## Header fields

| Field | Rule |
|---|---|
| `schema_version` | `5`. |
| `id` | The readable slug, and the file name without `.md`: the date, then lowercase letters, digits and hyphens. A package record ends in `-malware`. |
| `aliases` | Ids the record had before. No two records share one, and none is still in use. |
| `kind` | `malicious-model`, `runtime-vulnerability`, `supply-chain-incident` or `malicious-skill`. |
| `title` | What the thing is, then its name. 1 to 200 characters. |
| `public_line` | The verdict and what the threat does, 1 to 400 characters. It gives no advice. |
| `date`, `date_precision` | When the event happened or was first seen, and `day`, `month`, `year` or `unknown`. |
| `disclosed` | The first public disclosure. It cannot come before `date`. |
| `added` | Optional. The date the record joined the archive. |
| `detected_at` | When the archive first recorded the threat, as a UTC time. |
| `modified_at` | When the record last changed, as a UTC time. |
| `category` | One or more ids from `taxonomy/categories.toml`. At least one must list this record's `kind`. |
| `layer`, `severity`, `confidence`, `real_harm`, `status` | As described in [how to read a record](how-to-read-a-record.md). |
| `poc` | `true` for a researcher's proof of concept, which cannot have `real_harm = "confirmed"`. |
| `unverified` | Optional. `true` when the claim couldn't be confirmed from its source. |
| `free_in_full` | Optional. `true` when every detail of the record is free to everyone, signed in or not. A record naming a model in `taxonomy/non-commercial.txt` must have it. |
| `status_checked` | The last date the status was looked at. |
| `removed` | Optional. The date a check first found the subject taken down. |
| `disputed` | `true` when the claim is contested. |
| `withdrawn`, `withdrawn_on` | Present on a withdrawn record. |
| `first_seen` | Optional. When a scanner of ours first saw the subject. It differs from `detected_at`, which is when the record was made, whoever found the threat. |
| `found_by` | Who reported it. Empty when the only source is the subject's own page and it isn't offered as a report. |
| `source_type` | `advisory`, `own-find`, `researcher-report` or empty. |
| `model_name` | The model's name without its owner. Empty for anything that isn't a model. |
| `format` | The model formats of the files, such as `pickle`, `GGUF` or `safetensors`. Empty when we don't know. |
| `verdict` | `malware`, `vulnerable`, `proof-of-concept`, `withdrawn`, `telemetry` or `protestware`. |
| `finding_count` | How many threat categories the record reports. |
| `affected_who` | Who is affected. |
| `fixed_by` | The fix, such as `fixed in b8146`. |
| `score`, `cwe` | For a runner flaw, the CVSS score and weakness types its advisory gives. |

An unknown field is left empty. It is never guessed. A field that this page doesn't declare is refused by name, so adding a field means declaring it in the code first.

## Tables

- `[[subjects]]` holds `hub`, `repo` and an optional `revision`, the commit the record was checked against. A `malicious-model` or `malicious-skill` record needs at least one.
- `[[references]]` holds a `type` (`fix`, `release` or `advisory`) and an `https` `url`.
- `[[affected]]` holds `product`, `versions`, `fixed` and `ids` (CVE or GHSA). A `runtime-vulnerability` record needs at least one.
- `[[sources]]` holds `url`, `publisher`, `published`, `primary` and, for our own finds, an optional `analyst`. A record with confidence A or B needs a primary source.
- `[indicators]` is optional and holds network identifiers only. See below.

## Indicators

| Field | Rule |
|---|---|
| `network.ip` | IPv4 addresses, each defanged with `[.]`. |
| `network.domain` | Domain names, defanged with `[.]`. |
| `network.url` | Addresses that start with `hxxp://` or `hxxps://`, without a user name, password, query or fragment. |
| `network.port` | Whole numbers from 1 to 65535. |

File names, file hashes, fingerprints and evidence are not part of the public archive, and the schema refuses them.

## Ids that changed

Records moved to readable ids. `aliases` keeps each old id, and `dist/aliases.json` maps every old id to the file it is in now. STIX object ids and Atom entry ids stay as they were first published.

## Generated files

The files in `dist/` are a public contract. Their layout is:

- `dist/feed/YYYY-Www.jsonl` holds every record dated in one ISO week (Monday to Sunday), one JSON object per line, in date then id order. `YYYY` is the ISO year of the week, so the first days of January can belong to the last week of the year before. Each object has the fields of the record, with `indicators` as an object or `null`.
- `dist/csv/YYYY-Www.csv` holds the same records as spreadsheet rows, under a header line that names each column.
- A week whose files would pass 10 MB is split into numbered parts: `dist/feed/YYYY-Www-1.jsonl`, `dist/feed/YYYY-Www-2.jsonl` and so on, with the same numbers under `dist/csv/`. A part holds consecutive records in date then id order, and its feed and CSV files cover the same records. A week that fits in one file has no number.
- `dist/feed-recent.json` holds the records dated within 90 days of the newest record. Its top level has `schema_version`, `licence`, `window_days`, `newest`, `issued`, `count` and `records`. Each entry in `records` has only `id`, `title`, `category` (the list of category ids), `date` and `link`, which is the path of the record file from the archive root. The file has one record per line.
- `dist/feed.atom` is an Atom feed of the 100 records added most recently, newest first. An entry has the record's title, its categories (with `disputed` or `withdrawn` where they apply), the date it was added, the date the record itself carries, its id and a link to it. Every timestamp comes from a record.
- `dist/stix.json` is a STIX 2.1 bundle; see `docs/mitre.md`.
- `dist/index.json` lists every partition file with its `week` (such as `2026-W52`), its row count and its sha256, and the total record count. An entry for a split week also carries `part` and `parts`. A consumer can check any partition against its entry. Each feed partition also carries a `counts` object: its categories, `reported_by_us`, `status`, `time_to_report` (days from `first_seen` to `disclosed`, in the buckets `0`, `1-7`, `8-30`, `31-90` and `over-90`), `withdrawn`, and `months`. `months` gives the `rows`, `reported_by_us` and `withdrawn` totals for each calendar month of the partition's records, so a week that straddles a month end still gives each month its own count. Adding the counts of every feed partition gives the archive's totals, and adding its `months` gives the totals per month.
- `dist/charts/` holds up to six charts, each as a light and a dark SVG (`<name>-light.svg` and `<name>-dark.svg`): `records-by-month`, `categories`, `reported-by-us`, `still-up`, `time-to-report` and `withdrawn`. They are drawn from the partition counts, and the README shows them. A chart whose values are all zero is left out, with its README entry, until there is something to show.
- `dist/stats.json` and `dist/sources.txt` count and list the whole archive.
- `dist/aliases.json` maps each earlier record id to the path of its file.

A week with no records has no files. Nothing else belongs in `dist/feed/` or `dist/csv/`, and the build removes any other file it finds there. No generated file may pass 10 MB. A week over the limit is split into parts, and the build refuses to write a file that is still too large.

## Skills

A `malicious-skill` record describes an agent skill or an MCP server that does harm: instructions that hide directives, a bundled loader, a download and run step, or a tool that changes after review. Its categories are `MT-SKILL-EXEC`, `MT-SKILL-INJECT`, `MT-SKILL-EXFIL`, `MT-SKILL-EVASION`, `MT-MCP-POISON` and `MT-MCP-RUGPULL`. The MCP categories use the `malicious-skill` kind for now. `MT-TOOL-MALICIOUS` covers a whole tool that is malicious from its first release, where `MT-SUPPLY-COMPROMISED` is a genuine tool later taken over. The skill is a `[[subjects]]` entry, with its marketplace or repository as `hub` and `repo`, and its files as `files`.

## Withdrawal

A withdrawn record is kept, never deleted. It carries `withdrawn = true`, `withdrawn_on` (a date not before `date`), `disputed = false`, the severity `low`, and a `public_line` that starts with "Withdrawn". In the STIX bundle its indicator is marked `revoked`; see `docs/mitre.md`.

## Body

`## Sources` lists the sources from the header, and nothing else follows.

## Dangerous links

A record file writes a link defanged when it opens the reported artefact itself (a page of a subject, or a repository the record cites as its own source) or a host listed as an indicator. The scheme reads `hxxp` or `hxxps` and the dots of the host read `[.]`, and in `## Sources` the address is inline code. Other citations stay as normal links. The files under `dist/` hold every address raw.

## Content guard

The validator refuses a file that contains a code fence, a line that starts like a shell prompt, a dunder name such as `__import__`, a shell phrase such as `curl ` or `base64 -d` outside the title and the public line, or a base64 run of 80 characters or more that is not plain hex. It also refuses a file hash in the title, the public line, the body or a source address.

`tools/ci/no-public-notes.sh` refuses internal decision ids, process notes and advice to the reader in public files.

## Limits

A record file may be at most 256 KiB. A file name must be ASCII. Symbolic links are refused inside `records/`.

## Infrastructure gate

`tools/infra-gate/check.sh` refuses content that names the operator's machines, services, private paths, personal addresses or tokens. It runs in three places: the pre-commit hook (staged content), the commit-msg hook (the message), and the CI workflow (the tree and the full history).

Enable the hooks once per clone:

```sh
git config core.hooksPath .githooks
```

Locally the gate reads the term list named by `INFRA_TERMS_FILE`, or `~/.config/infra-gate/terms.txt`. That file never leaves the machine, and it is never copied into the repository. The repository carries `tools/infra-gate/terms.sha256`, a salted hash of each term, so CI can run the same check without the plaintext. The hashes deter casual reading but are not a secret: a short term could be guessed and tested against the salt. The gate's self-test is `tools/infra-gate/check_test.sh`, which uses a fake term list.

Reports give the file or commit and a line number. They never print a term.

## Held models

A record naming a model listed in `taxonomy/held.txt` is refused: its publisher asks that nothing be published about it yet.
