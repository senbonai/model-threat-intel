+++
id = "2026-10-27-dushyant9911-checkpoint-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: dushyant9911/checkpoint-rce-poc"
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
repo = "dushyant9911/checkpoint-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/dushyant9911/checkpoint-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A repository with a script that builds a checkpoint folder, a script that reads it, and screenshots of the result. The README says the metadata file of a PyTorch distributed checkpoint is unpickled without checks, so reading it runs code. This supports the code on load claim.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/dushyant9911/checkpoint-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/dushyant9911/checkpoint-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
