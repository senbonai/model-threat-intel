+++
id = "2026-10-27-an0n3-pickle-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: an0n3/pickle-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "low"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
schema_version = 3
withdrawn = true
withdrawn_on = 2026-12-26

[[subjects]]
hub = "huggingface"
repo = "an0n3/pickle-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/an0n3/pickle-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
This record is withdrawn because no content that runs code was found. The file is a pickle header followed by zeros, with no import or call step. The reviews are set out under Corrections.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/an0n3/pickle-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found no code path in the file, so this record may not describe a threat.

Withdrawn on 2026-12-26 (Q-1073 and Q-1080): independent re-review agreed with the earlier "not a threat" verdict, and the record is withdrawn. The file is a 5 MB pickle protocol 5 header followed by zeros. No import or call opcode appears anywhere in it, and the parser stops at the second byte, so the file runs no code. The README's denial of service claim was not tested and is not confirmed.

Corrected on 2026-12-26: the summary now says that the record is withdrawn and why, and the severity changes from critical to low, because a withdrawn record carries the lowest severity.
