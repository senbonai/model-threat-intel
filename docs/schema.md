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
| `kind` | `malicious-model`, `runtime-vulnerability`, `supply-chain-incident` or `malicious-skill`. |
| `title` | One line, 1 to 200 characters. |
| `date` | When the event happened, or when it was first seen. A calendar date that exists. |
| `date_precision` | `day`, `month`, `year` or `unknown`. |
| `disclosed` | The first public disclosure. It cannot come before `date`. |
| `added` | Optional. The date the record joined the archive. The collector writes it, and `mti added` fills it from git history (the UTC day of the commit that first added the file). A record without it counts as added on `disclosed`. |
| `category` | One or more ids from `taxonomy/categories.toml`. At least one must list this record's `kind`. |
| `layer` | `file`, `template`, `runner`, `weights` or `other`. |
| `severity` | `low`, `medium`, `high` or `critical`. What has happened, not how bad it could be. |
| `confidence` | `A` (primary source, vendor or victim), `B` (research firm or mainstream press with checkable detail), `C` (second hand only) or `D` (disputed). |
| `real_harm` | `confirmed`, `none-known` or `unknown`. |
| `poc` | `true` for a researcher's proof of concept. A proof of concept cannot have `real_harm = "confirmed"`. |
| `status` | `live`, `disabled`, `removed` or `unknown`, as of `status_checked`. |
| `status_checked` | The last date the status was looked at. |
| `disputed` | `true` when the claim is contested. In the STIX bundle such a record is marked with low confidence, the labels `disputed` and `unverified`, and the type `anomalous-activity`; see `docs/mitre.md`. |
| `first_seen` | Optional. When our own scanners first saw the subject, as a UTC time to the second, written `2026-12-26T10:00:00Z`. It cannot be later than `status_checked`. |
| `withdrawn` | Optional. `true` when a record was published in error and is withdrawn. Left out means `false`. See the withdrawal section. |
| `withdrawn_on` | Optional. The date the record was withdrawn. It cannot come before `date`, and it is required when `withdrawn` is `true`. |
| `schema_version` | Optional. `1` when left out, `2` for a record with an `[indicators]` table, `3` for a record with an `[evidence]` table or a withdrawal, `4` for the `MT-TOOL-MALICIOUS` category. The newest version is `4`. |

## Tables

- `[[subjects]]` holds a hub repository. A `malicious-model` or `malicious-skill` record needs at least one. A `supply-chain-incident` record needs a subject or an affected product. The `repo` of a Hugging Face subject is written `owner/name`. Each `files` entry has a 64 hex digit `sha256` and a `name`.
- `[[affected]]` holds a product and its versions. A `runtime-vulnerability` record needs at least one. Each `ids` entry is a CVE or GHSA identifier.
- `[[sources]]` holds the public sources. Every record needs at least one. Each `url` starts with `https://` or `http://` and has no spaces. A record with confidence A or B needs at least one source marked `primary = true`.
A source may also name an `analyst`, the person who did the hand analysis behind it. It is text, and it is allowed only on a source whose `publisher` is `Senbonzakura`, and only when the record's `[evidence]` table has a `ticket`. An `analyst` without a `ticket` is refused, and so is a `ticket` without an `analyst`.

- `[indicators]` is optional. It holds the identifiers of the threat, and nothing else. See the indicators section below.

## Indicators

An `[indicators]` table holds the public identifiers a reader can match against: network addresses and the file sha256. It needs `schema_version = 2` or later. Every group and every field is optional, and a field that is not in the list below is refused by name, so a payload, code or a command has nowhere to go.

Fuzzy hashes, fingerprints, template hashes and uploading accounts are not in the public archive. They are held in the intel site's account tier, so the table has no field for them and refuses them by name.

```toml
schema_version = 2

[indicators.network]
ip = ["203.0.113[.]7"]
domain = ["evil[.]example"]
url = ["hxxps://evil[.]example/loader"]
port = [443]

[indicators.file]
sha256 = ["64 hex digits"]
```

| Field | Rule |
|---|---|
| `network.ip` | IPv4 addresses. Each one must contain `[.]` and read as an IPv4 address once `[.]` is replaced by a dot. A bare address is refused. |
| `network.domain` | Domain names, defanged with `[.]`. Each label is letters, digits and hyphens, and there are at least two labels. |
| `network.url` | Web addresses that start with `hxxp://` or `hxxps://`. The host must contain `[.]`. The address keeps its scheme, host, port and path. A user name or password, a query or a fragment is refused, so the author removes it first. The address is one line with no spaces, at most 2048 characters. A `http://` or `https://` address is a live link and is refused. |
| `network.port` | Whole numbers from 1 to 65535. |
| `file.sha256` | 64 hex digits. |

Every network indicator is defanged, so a reader cannot click it or resolve it by copying it. The archive does not store the value of a payload, the text of a template, any code or any command. The content guard still applies to the whole file.

## Generated files

The files in `dist/` are a public contract. Their layout is:

- `dist/feed/YYYY-Www.jsonl` holds every record dated in one ISO week (Monday to Sunday), one JSON object per line, in date then id order. `YYYY` is the ISO year of the week, so the first days of January can belong to the last week of the year before. Each object has the fields of the record, the `summary` and the `indicators` object or `null`, as described above.
- `dist/csv/YYYY-Www.csv` holds the same records as spreadsheet rows, under a header line.
- A week whose files would pass 10 MB is split into numbered parts: `dist/feed/YYYY-Www-1.jsonl`, `dist/feed/YYYY-Www-2.jsonl` and so on, with the same numbers under `dist/csv/`. A part holds consecutive records in date then id order, and its feed and CSV files cover the same records. A week that fits in one file has no number.
- `dist/feed-recent.json` holds the records dated within 90 days of the newest record. Its top level has `schema_version`, `licence`, `window_days`, `newest`, `issued`, `count` and `records`. Each entry in `records` has only `id`, `title`, `category` (the list of category ids), `date` and `link`, which is the path of the record file from the archive root. The file has one record per line.
- `dist/feed.atom` is an Atom feed of the 100 records added most recently, newest first. An entry has the record's title, its categories (with `disputed` or `withdrawn` where they apply), the date it was added, the date the record itself carries, its id and a link to it. Every timestamp comes from a record.
- `dist/stix.json` is a STIX 2.1 bundle; see `docs/mitre.md`.
- `dist/index.json` lists every partition file with its `week` (such as `2026-W52`), its row count and its sha256, and the total record count. An entry for a split week also carries `part` and `parts`. A consumer can check any partition against its entry. Each feed partition also carries a `counts` object: its categories, `reported_by_us`, `status`, `time_to_report` (days from `first_seen` to `disclosed`, in the buckets `0`, `1-7`, `8-30`, `31-90` and `over-90`), `withdrawn`, and `months`. `months` gives the `rows`, `reported_by_us` and `withdrawn` totals for each calendar month of the partition's records, so a week that straddles a month end still gives each month its own count. Adding the counts of every feed partition gives the archive's totals, and adding its `months` gives the totals per month.
- `dist/charts/` holds up to six charts, each as a light and a dark SVG (`<name>-light.svg` and `<name>-dark.svg`): `records-by-month`, `categories`, `reported-by-us`, `still-up`, `time-to-report` and `withdrawn`. They are drawn from the partition counts, and the README shows them. A chart whose values are all zero is left out, with its README entry, until there is something to show.
- `dist/stats.json` and `dist/sources.txt` count and list the whole archive.

A week with no records has no files. Nothing else belongs in `dist/feed/` or `dist/csv/`, and the build removes any other file it finds there. No generated file may pass 10 MB. A week over the limit is split into parts, and the build refuses to write a file that is still too large.

## Migration from monthly to weekly partitions

Earlier builds wrote one feed file and one CSV file per calendar month, `dist/feed/YYYY-MM.jsonl` and `dist/csv/YYYY-MM.csv`. The weekly layout replaces them.

- Run `mti build` once. It writes the weekly files and removes the monthly ones, which it treats as stale. No record needs an edit.
- No weekly file has a monthly name, so a link or script that opened `dist/feed/2026-11.jsonl` must now open the weeks that fall in November. `dist/index.json` lists each file with its `week`, and each feed entry's `counts.months` gives the month totals.
- Each record still appears in exactly one feed file, so a consumer that reads every feed file still gets every record once.
- `dist/feed-recent.json` no longer carries the `categories` object, which is the taxonomy and lives in `taxonomy/categories.toml`. Each record in it has only the five fields listed above. Read the full record from its `link` for the rest.
- `counts` gains `months`. A consumer that reads `counts` for the archive totals needs no change.

## Migration from version 3 to version 4

Version 4 adds the `MT-TOOL-MALICIOUS` category, for an agent skill, MCP server or plugin that is malicious as published. It adds no field, and every version 1 to 3 record stays valid without any edit.

- `dist/index.json` and `dist/feed-recent.json` move to `schema_version` 4. Each record in the feeds still gives its own `schema_version`.

## Migration from version 2 to version 3

Version 3 adds the `malicious-skill` kind, the `MT-SKILL-*` and `MT-MCP-*` categories, `MT-WEIGHT-BACKDOOR`, the optional `[evidence]` table, and the optional `withdrawn` and `withdrawn_on` fields. Every version 1 and version 2 record stays valid without any edit.

- `dist/feed.json` moves to `schema_version` 3. Each record in it still gives its own `schema_version`.

## Migration from version 1 to version 2

Version 1 is every record written before this change. Those records have no `schema_version` line, and they stay valid without any edit.

- Version 2 adds the optional `schema_version` field and the optional `[indicators]` table.
- To add indicators to an existing record, add `schema_version = 2` to its header and then the table. Do not change anything else in the record.
- `dist/feed.json` moves to `schema_version` 2. Each record in it gives its own `schema_version`, and an `indicators` object, or `null` when the record has no indicators table.
- No record in the archive has indicators yet. They are added later from reviewed sources, not by the tool.

## Skills

A `malicious-skill` record describes an agent skill or an MCP server that does harm: instructions that hide directives, a bundled loader, a download and run step, or a tool that changes after review. Its categories are `MT-SKILL-EXEC`, `MT-SKILL-INJECT`, `MT-SKILL-EXFIL`, `MT-SKILL-EVASION`, `MT-MCP-POISON` and `MT-MCP-RUGPULL`. The MCP categories use the `malicious-skill` kind for now. `MT-TOOL-MALICIOUS` covers a whole tool that is malicious from its first release, where `MT-SUPPLY-COMPROMISED` is a genuine tool later taken over. The skill is a `[[subjects]]` entry, with its marketplace or repository as `hub` and `repo`, and its files as `files`.

## Evidence

An `[evidence]` table records how one of our own scanners reached a finding, so anyone can repeat the check with an open tool. It needs `schema_version = 3` or later, and it appears only on a first party record: a record with a source whose `publisher` is `Senbonzakura`. Every first party record has an `[evidence]` table, and an `[evidence]` table needs such a source.

```toml
[evidence]
scanner = "senbonzakura-guard/1"
scanner_version = "workbench 1.0.0"
rule_pack = { version = 9, sha256 = "64 hex digits" }
rules = ["SZ-PICKLE-001"]
revision = "40 hex digits"
read = [{ file = "pytorch_model.bin", sha256 = "64 hex digits", member = "archive/data.pkl", member_sha256 = "64 hex digits" }]
observed = ["imports: builtins.exec"]
second_reader = "not run"
scan_key = "64 hex digits"
```

| Field | Rule |
|---|---|
| `scanner` and `scanner_version` | Text, not blank. |
| `rule_pack` | A table with `version`, a whole number of 1 or more, and `sha256`, 64 hex digits. |
| `rules` | One or more rule ids: 1 to 64 capitals, digits, hyphens or underscores. |
| `revision` | The exact hub commit that was scanned, 40 hex digits. |
| `read` | One or more files the scanner read. Each has a `file` name and a 64 hex digit `sha256`. A `member` inside the file needs its own 64 hex digit `member_sha256`, and a `member_sha256` without a `member` is refused. |
| `observed` | One or more facts, 1 to 200 characters each, in plain words. |
| `second_reader` | What a second reader found, or the words `not run`. |
| `scan_key` | 64 hex digits. |
| `ticket` | Optional. The ticket that records a hand analysis, 1 to 64 letters, digits, dots, hyphens or underscores, starting with a letter or digit. It is required when a source names an `analyst`, and refused otherwise. |

The table holds hashes, rule ids and observed facts only. It has no field for a payload, code or template text, and any other key is refused by name. The fact is published with where it sits, never the bytes.

## Withdrawal

A withdrawn record is kept, never deleted. It needs `schema_version = 3` or later and carries:

- `withdrawn = true` and `withdrawn_on`, a date not before `date`;
- `disputed = false`, because a withdrawal settles the claim;
- its reason under `## Corrections`, in plain words, with the date.

A withdrawn record carries the lowest severity, `low`. Its summary starts with `This record is withdrawn because`, after any warning line, and gives the reason. The validator refuses a withdrawn record that breaks either rule, and the collector applies both when it mirrors a source's withdrawal.

In the STIX bundle the indicator of a withdrawn record is marked `revoked`; see `docs/mitre.md`.

`withdrawn_on` without `withdrawn = true` is refused. A record that is not withdrawn leaves both fields out.

## Body

- `## Summary` has text in it.
- `## Sources` lists the sources.
- `## Corrections` records every change made after publication, with the date. An empty list is written as "None yet".
- A disputed record, or one with confidence C or D, has a line that starts with `> Warning:` in its body.

## Content guard

The validator refuses a file that contains a code fence, a line that starts like a shell prompt, a dunder name such as `__import__`, a shell phrase such as `curl ` or `base64 -d` outside the title and the summary, or a base64 run of 80 characters or more that is not plain hex. Hashes pass. The guard keeps records to ids, hashes, counts and citations.

## Limits

A record file may be at most 256 KiB. A file name must be ASCII. Symbolic links are refused inside `records/`.

The title and the `## Summary` section may name a command in words, because a record describes a threat and the threat is often a command. Every other part of the file is checked for command phrases, including the sources and corrections.

## Infrastructure gate

`tools/infra-gate/check.sh` refuses content that names the operator's machines, services, private paths, personal addresses or tokens. It runs in three places: the pre-commit hook (staged content), the commit-msg hook (the message), and the CI workflow (the tree and the full history).

Enable the hooks once per clone:

```sh
git config core.hooksPath .githooks
```

Locally the gate reads the term list named by `INFRA_TERMS_FILE`, or `~/.config/infra-gate/terms.txt`. That file never leaves the machine, and it is never copied into the repository. The repository carries `tools/infra-gate/terms.sha256`, a salted hash of each term, so CI can run the same check without the plaintext. The hashes deter casual reading but are not a secret: a short term could be guessed and tested against the salt. The gate's self-test is `tools/infra-gate/check_test.sh`, which uses a fake term list.

Reports give the file or commit and a line number. They never print a term.
