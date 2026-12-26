+++
id = "2026-10-27-mrw0r57-torch-export-load-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: mrw0r57/torch-export-load-rce-poc"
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
repo = "mrw0r57/torch-export-load-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/mrw0r57/torch-export-load-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated security research repository. The README says only that access is restricted and that artifacts are held for a disclosure channel, and gives no mechanism. The repository holds build and load scripts and two PyTorch export files, which fit the record's claim but are not described.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/mrw0r57/torch-export-load-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/mrw0r57/torch-export-load-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
