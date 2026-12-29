+++
id = "2026-10-27-abdulb4s1t-keras-pickle-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: abdulb4s1t/keras-pickle-rce-poc"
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
repo = "abdulb4s1t/keras-pickle-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/abdulb4s1t/keras-pickle-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A proof of concept for a bounty disclosure against Keras. The model card says the Keras loader for pickled models is hard coded to load with safe mode off, which can lead to remote code execution through a Lambda layer. The page names a full report file and a standalone script, and shows no tags. The page says the repository is gated and its files need the conditions accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/abdulb4s1t/keras-pickle-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/abdulb4s1t/keras-pickle-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
