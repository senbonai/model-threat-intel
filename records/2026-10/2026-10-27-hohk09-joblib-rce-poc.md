+++
id = "2026-10-27-hohk09-joblib-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: HoHk09/joblib-rce-poc"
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
repo = "HoHk09/joblib-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/HoHk09/joblib-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A public research proof of concept for a joblib file that bypasses a named pickle scanner. The README says the file runs one system command when loaded with joblib, and warns against loading it on an untrusted host. The repository holds one joblib file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/HoHk09/joblib-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/HoHk09/joblib-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
