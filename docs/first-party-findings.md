# First party findings

Some records are our own finds. Their publisher is Senbonzakura and their `source_type` is `own-find`.

## What we publish

The name, the verdict, the date and one line on what the threat does. The record is one of the files in `records/`, with the same header as every other record, and its `confidence` grade says how well the claim is supported, using the grades in [how to read a record](how-to-read-a-record.md).

When a person analysed the finding by hand, their name appears as the `analyst`.

The evidence behind a finding isn't part of the public archive.

## How a record is withdrawn

A record is withdrawn when it was published in error. A withdrawn record is never deleted. It gets `withdrawn = true`, `withdrawn_on`, `disputed = false`, the lowest `severity`, and a `public_line` that starts with "Withdrawn". The [withdrawn records](withdrawn.md) page lists every one.

## Reporting a problem

If you think a finding is wrong, open an issue on this repository and give the record's file name.
