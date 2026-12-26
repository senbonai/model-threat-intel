+++
id = "2026-10-27-faturochman13-huntr-mfv-mlx-vlm-chat-template-ssti-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Faturochman13/huntr-mfv-mlx-vlm-chat-template-ssti-rce-poc"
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
repo = "Faturochman13/huntr-mfv-mlx-vlm-chat-template-ssti-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Faturochman13/huntr-mfv-mlx-vlm-chat-template-ssti-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for a template injection flaw in the mlx vlm loader. The README says a chat template in the tokenizer config is rendered with an unsandboxed template engine, so it runs commands when a chat turn is built rather than at file load. The repository holds a script and a tokenizer config file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Faturochman13/huntr-mfv-mlx-vlm-chat-template-ssti-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Faturochman13/huntr-mfv-mlx-vlm-chat-template-ssti-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
