+++
id = "2026-10-27-gflb-hf-rce01-858c-gflb-exo-pickle-rce-91a2"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: gflb-hf-rce01-858c/gflb-exo-pickle-rce-91a2"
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
repo = "gflb-hf-rce01-858c/gflb-exo-pickle-rce-91a2"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/gflb-hf-rce01-858c/gflb-exo-pickle-rce-91a2"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A Hugging Face repository. Its name describes a route to running code when a model is loaded through a serialised object. The published metadata does not clearly support the claim. Its published tags are pytorch, qwen3, gflb pickle rce 91a2. Its file list includes pickle or PyTorch files. The hub has disabled the repository. The README could not be read through the API, so this summary rests on the published metadata. The file review of 2026-12-26 did not cover this record.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/gflb-hf-rce01-858c/gflb-exo-pickle-rce-91a2

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's published metadata. The metadata does not clearly support the claim.
