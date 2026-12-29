+++
id = "2026-10-27-faturochman13-huntr-mfv-mlx-vlm-chat-template-ssti-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Faturochman13/huntr-mfv-mlx-vlm-chat-template-ssti-rce-poc"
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
A security research proof of concept describing a template injection flaw in the mlx-vlm library, in which a chat template in a tokenizer config file is rendered and allegedly runs an embedded command during a chat turn. The page labels the repository as security research only. Access requires accepting the conditions, because the repository is gated. The page shows no tags, and its metadata warning says the repository card is empty or missing metadata. The card names poc.py and tokenizer_config.json.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Faturochman13/huntr-mfv-mlx-vlm-chat-template-ssti-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Faturochman13/huntr-mfv-mlx-vlm-chat-template-ssti-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
