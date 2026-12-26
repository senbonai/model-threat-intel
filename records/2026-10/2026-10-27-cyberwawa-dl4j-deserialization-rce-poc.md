+++
id = "2026-10-27-cyberwawa-dl4j-deserialization-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: cyberwawa/dl4j-deserialization-rce-poc"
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
repo = "cyberwawa/dl4j-deserialization-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/cyberwawa/dl4j-deserialization-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated repository with two proof of concept scripts and two archives. The README says a preprocessor file inside a model zip is deserialised with no object filter, which runs code on load, and that tar.gz extraction has no path check, which lets files land outside the target folder. This supports the code on load claim and an archive traversal claim.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/cyberwawa/dl4j-deserialization-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/cyberwawa/dl4j-deserialization-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
