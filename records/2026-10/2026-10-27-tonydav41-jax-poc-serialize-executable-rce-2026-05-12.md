+++
id = "2026-10-27-tonydav41-jax-poc-serialize-executable-rce-2026-05-12"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: tonydav41/jax-poc-serialize-executable-rce-2026-05-12"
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
repo = "tonydav41/jax-poc-serialize-executable-rce-2026-05-12"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/tonydav41/jax-poc-serialize-executable-rce-2026-05-12"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A Hugging Face model whose own name advertises a remote code execution proof of concept; it runs code when the model is loaded. Confirm against its model card before relying on it.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/tonydav41/jax-poc-serialize-executable-rce-2026-05-12

## Corrections

None yet. Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the summary and has not been reviewed by a person.
