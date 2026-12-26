# First party findings

Some records are our own finds. For these, the publisher is Senbonzakura, and each one carries the evidence needed to repeat the check with open tools. This page explains how to read those records, how to repeat a check, and how a record is withdrawn.

## What a first party record is

A first party record has a source whose publisher is Senbonzakura. It is one of the records in `records/`, with the same header and body as every other record. Its `confidence` grade says how well the claim is supported, using the grades in [how to read a record](how-to-read-a-record.md).

When a person analysed the finding by hand, their name appears as the `analyst`. A finding that no one has analysed by hand has no analyst.

## The evidence table

A first party record has an `[evidence]` table. It says how the finding was reached, so that anyone can repeat the check:

| Field | What it says |
|---|---|
| `scanner` and `scanner_version` | The tool and its version that reached the finding. |
| `rule_pack` | The version and hash of the rules the tool used. |
| `rules` | The rule ids that matched. |
| `revision` | The exact commit on the hub that was checked. |
| `read` | Each file that was read, with its hash. For a file that is an archive, each member read has its own hash. |
| `observed` | The facts seen, in plain words, such as the names of the modules a file imports. |
| `second_reader` | What a second reader found, or `not run` when no second reader checked it. |
| `scan_key` | An identifier for the scan, so a result can be matched to its run. |

The table holds hashes, rule ids and facts only. It never holds a payload, code or the text of a template. A fact is published with where it sits in the file, never the bytes.

## How to repeat a check

1. Open the record and note the `revision`, the file names and their hashes.
2. Download that exact revision from the hub. Don't use the latest version of the repository, because it may have changed.
3. Check the sha256 hash of each file against the record. If a hash differs, you have a different file, and the record doesn't describe it.
4. Open each member that the record names, and confirm the fact in `observed` with an open tool. For a pickle file, `pickletools` can list the opcodes. For a GGUF file, a header dump shows the metadata.
5. Compare what you see with the record's `observed` facts. Note whether you get the same result.

The archive publishes the facts and where they sit in the file, never the bytes. Open the files in a sandbox, not on a machine you use for work.

## How a record is withdrawn

A record is withdrawn when it was published in error. For example, a file turns out not to carry what we said, or a source was misread. A withdrawn record is never deleted, so its history stays visible. It's changed in these ways:

- `withdrawn = true`, with `withdrawn_on` set to the date of the withdrawal.
- `disputed = false`, because a withdrawal settles the claim.
- The reason is written under Corrections, in plain words, with the date.
- `severity` is set to `low`, the lowest level.
- The summary starts with "This record is withdrawn because" and gives the reason.

A withdrawn record doesn't count as a finding. The [withdrawn records](withdrawn.md) page lists every withdrawn record, with the date it was withdrawn. That page is generated from the records, so it's always up to date.

## Reporting a problem

If you think a first party finding is wrong, open an issue on this repository. Give the record's file name and the step where your result differs. A finding that can't be repeated is treated as a problem with the record, and it is corrected or withdrawn.
