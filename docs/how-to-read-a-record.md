# How to read a record

Each record is one short file about one threat. This page explains each part of a record, so you can check a claim for yourself before you rely on it.

## The two parts

1. A header with the facts, between two lines of `+++`. Its `public_line` says in a sentence or two what the threat is.
2. The sources, with their dates and who published them.

A record doesn't include code, a payload, a command or the text of a template.

## The header

| Field | What it tells you |
|---|---|
| `title` | What the thing is, then its name. |
| `public_line` | The verdict and what the threat does. "Said to" marks a claim its author makes. |
| `kind` | The type of threat. A `malicious-model` is a model file on a hub that carries code, a payload, a poisoned template or a backdoor. A `runtime-vulnerability` is a hole in a program that runs models. A `supply-chain-incident` is a compromised release, a look-alike name or a reused namespace in AI tools. A `malicious-skill` is an agent skill, package or MCP server that does harm. |
| `date` | When the event happened, or when it was first seen. `date_precision` says whether that is a day, a month, a year or unknown. |
| `disclosed` | The date the threat was first made public. |
| `modified_at` | When the record last changed. |
| `verdict` | What it is: `malware`, `vulnerable`, `proof-of-concept`, `withdrawn`, `telemetry` or `protestware`. |
| `affected_who`, `fixed_by` | Who is affected, and the fix when there is one. |
| `category` | One or more codes, such as `MT-EXEC-DESERIALISE`. The full list, with what each code means, is in the README. |
| `layer` | Where the threat sits: `file`, `template`, `runner`, `weights` or `other`. |
| `severity` | How serious what happened is: `low`, `medium`, `high` or `critical`. It describes what has happened, not what could happen. |
| `confidence` | How well the claim is supported. `A` means a primary source, such as the publisher or the people affected. `B` means a research firm or mainstream press with details you can check. `C` means second-hand only. `D` means the claim is disputed. |
| `real_harm` | `confirmed` when someone has been harmed, `none-known` when no harm has been reported, and `unknown` when we don't know. |
| `poc` | `true` when a researcher built the file to show that a technique works. It never counts as harm to a real user. |
| `unverified` | `true` when the claim couldn't be confirmed from its source. |
| `free_in_full` | `true` when every detail of the record is free to everyone, signed in or not. Records about models that allow non commercial use only are marked this way. |
| `status` | `live`, `disabled`, `removed` or `unknown`, as of `status_checked`. This is a snapshot, so look at the date before you rely on it. |
| `disputed` | `true` when the claim is contested. |
| `withdrawn` | `true` when a record was published in error. The [withdrawn records](withdrawn.md) page lists them. |
| `found_by`, `source_type` | Who reported it, and whether that was an `advisory`, a `researcher-report` or our own find. |
| `aliases` | Ids the record had before, so old links can still be followed. `dist/aliases.json` maps each to its file. |

The full list of fields is in the [schema](schema.md).

## How to check a claim

1. Open the primary source and find the fact the record states.
2. Check the date. A source from before the record's `date` may describe something else.
3. Look at `status` and `status_checked`. A file that was live when we last looked may have been removed since.

If you find a claim that the sources don't support, tell us in an issue on the repository. Include the record's file name and the source you checked.

## What a record doesn't tell you

A record describes a threat, not the people who use a file. A record doesn't prove that a file has run on anyone's machine unless its `real_harm` says `confirmed`. A record with `real_harm` set to `none-known` means no harm has been reported to us, not that none happened.
