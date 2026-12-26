+++
id = "2026-10-27-ryanwms24-joblib-poc-03-rce-compressed"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryanwms24/joblib-poc-03-rce-compressed"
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
repo = "ryanwms24/joblib-poc-03-rce-compressed"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryanwms24/joblib-poc-03-rce-compressed"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A bug bounty proof of concept for code execution through a compressed joblib file. The README says the file runs code when loaded with the joblib loader and that the format is meant to pass the named scanners. It warns against loading the file outside an isolated environment. The repository holds one joblib file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryanwms24/joblib-poc-03-rce-compressed
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ryanwms24/joblib-poc-03-rce-compressed

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
