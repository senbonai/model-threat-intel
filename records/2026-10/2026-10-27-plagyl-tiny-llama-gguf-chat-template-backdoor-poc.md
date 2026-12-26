+++
id = "2026-10-27-plagyl-tiny-llama-gguf-chat-template-backdoor-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: plagyl/tiny-llama-gguf-chat-template-backdoor-poc"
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
repo = "plagyl/tiny-llama-gguf-chat-template-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/plagyl/tiny-llama-gguf-chat-template-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The README contains only a licence header, so it gives no description of the file. The repository holds one GGUF file whose name describes a backdoored chat template. The name does not describe code that runs during loading, so the record's claim cannot be checked from the README.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/plagyl/tiny-llama-gguf-chat-template-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/plagyl/tiny-llama-gguf-chat-template-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
