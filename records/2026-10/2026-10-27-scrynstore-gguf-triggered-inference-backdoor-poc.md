+++
id = "2026-10-27-scrynstore-gguf-triggered-inference-backdoor-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ScrynStore/gguf-triggered-inference-backdoor-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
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
repo = "ScrynStore/gguf-triggered-inference-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ScrynStore/gguf-triggered-inference-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The name refers to a triggered inference backdoor in a GGUF model. The page has no prose description, only usage instructions for local model apps, and it lists the architecture as trigger_classifier. GGUF is its only tag, and the repository is gated with no file names shown.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/gguf-triggered-inference-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ScrynStore/gguf-triggered-inference-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description does not support the claim, as far as the page shows.
