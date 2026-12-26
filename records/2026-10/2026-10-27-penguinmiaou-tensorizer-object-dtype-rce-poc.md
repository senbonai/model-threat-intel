+++
id = "2026-10-27-penguinmiaou-tensorizer-object-dtype-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: penguinmiaou/tensorizer-object-dtype-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "unknown"
status_checked = 2026-10-27
disputed = false

[[subjects]]
hub = "huggingface"
repo = "penguinmiaou/tensorizer-object-dtype-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/penguinmiaou/tensorizer-object-dtype-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for code execution through object dtype handling in the Tensorizer tensor file format. The README says the loader passes an unvalidated dtype from the file header to the array constructor, so an object dtype makes the loader read attacker controlled memory. The repository holds the script and one tensor file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/penguinmiaou/tensorizer-object-dtype-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/penguinmiaou/tensorizer-object-dtype-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
