+++
id = "2026-10-27-ryanwms24-llava-poc-rce-torch-load"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryanwms24/llava-poc-rce-torch-load"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false

[[subjects]]
hub = "huggingface"
repo = "ryanwms24/llava-poc-rce-torch-load"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryanwms24/llava-poc-rce-torch-load"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
LLaVA's torch load path is the remote code execution flaw this bug bounty proof of concept covers. The card warns against loading outside an isolated environment. The page shows no tags and no file names.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryanwms24/llava-poc-rce-torch-load
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ryanwms24/llava-poc-rce-torch-load

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
