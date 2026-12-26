+++
id = "2026-10-27-romandaripper-synalinks-json-deser-rce-mfv-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: romandaripper/synalinks-json-deser-rce-mfv-poc"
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
repo = "romandaripper/synalinks-json-deser-rce-mfv-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/romandaripper/synalinks-json-deser-rce-mfv-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for code execution when a JSON program is deserialised in a Keras based framework. The README says the loader runs code from the program file on load and that the issue was disclosed through a bug bounty platform's model file track. The repository holds a generator script and the program file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/romandaripper/synalinks-json-deser-rce-mfv-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/romandaripper/synalinks-json-deser-rce-mfv-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
