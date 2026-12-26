# How to read a record

Each record is one short file about one threat. This page explains each part of a record, so you can check a claim for yourself before you rely on it.

## The three parts

A record has three parts, in this order:

1. A header with the facts, between two lines of `+++`.
2. A summary in plain sentences.
3. The sources, with their dates and who published them.

The summary doesn't include code, a payload, a command or the text of a template. A record says what a file or a release does, where it sits, and where you can read about it. It never asks you to run anything.

## The header

| Field | What it tells you |
|---|---|
| `title` | A short description of the threat in plain words. |
| `kind` | The type of threat. A `malicious-model` is a model file on a hub that carries code, a payload, a poisoned template or a backdoor. A `runtime-vulnerability` is a hole in a program that runs models. A `supply-chain-incident` is a compromised release, a look alike name or a reused namespace in AI tools. A `malicious-skill` is an agent skill or an MCP server that does harm. |
| `date` | When the event happened, or when it was first seen. `date_precision` says whether that is a day, a month, a year or unknown. |
| `disclosed` | The date the threat was first made public. |
| `category` | One or more codes, such as `MT-EXEC-DESERIALISE`. The full list, with what each code means, is in the README. |
| `layer` | Where the threat sits: `file`, `template`, `runner`, `weights` or `other`. |
| `severity` | How serious what happened is: `low`, `medium`, `high` or `critical`. It describes what has happened, not what could happen. |
| `confidence` | How well the claim is supported. `A` means a primary source, such as the publisher or the people affected. `B` means a research firm or mainstream press with details you can check. `C` means second hand only. `D` means the claim is disputed. |
| `real_harm` | `confirmed` when someone has been harmed, `none-known` when no harm has been reported, and `unknown` when we don't know. |
| `poc` | `true` when a researcher built the file to show that a technique works. A proof of concept is kept because it helps people test their defences. It never counts as harm to a real user. |
| `status` | Whether the item is `live`, `disabled`, `removed` or `unknown`, as of `status_checked`. This is a snapshot, so look at the date before you rely on it. |
| `disputed` | `true` when the claim is contested. A disputed record also has a warning line at the top of its body. |
| `withdrawn` | `true` when a record was published in error and has been withdrawn. See the withdrawal section of [first party findings](first-party-findings.md). |

## The body

- **Summary.** The facts, in three to five plain sentences.
- **Sources.** Each source has a link, the publisher and the date it was published. A source marked as primary is the one the claim rests on. Start there.
- **Corrections.** Every change made after publication, with its date. If nothing has changed, it says "None yet".

A record with a confidence of `C` or `D`, or a record that is disputed, starts its body with a line that begins `> Warning:`. Read that line first.

## How to check a claim

1. Open the primary source and find the fact the summary states.
2. Check the date. A source from before the record's `date` may describe something else.
3. Look at `status` and `status_checked`. A file that was live when we last looked may have been removed since.
4. Read the Corrections section. If a claim has changed, the change is written there.

If you find a claim that the sources don't support, tell us in an issue on the repository. Include the record's file name and the source you checked.

## What a record doesn't tell you

A record describes a threat, not the people who use a file. A record doesn't prove that a file has run on anyone's machine unless its `real_harm` says `confirmed`. A record with `real_harm` set to `none-known` means no harm has been reported to us, not that none happened.
