+++
id = "2026-10-27-rishavkumarthapa01-msgpack-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: rishavkumarthapa01/msgpack-rce-poc"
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
repo = "rishavkumarthapa01/msgpack-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/rishavkumarthapa01/msgpack-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A Hugging Face model whose own name advertises a remote code execution proof of concept; it runs code when the model is loaded. Confirm against its model card before relying on it.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/rishavkumarthapa01/msgpack-rce-poc

## Corrections

None yet. Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the summary and has not been reviewed by a person.
