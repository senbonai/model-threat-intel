+++
id = "2026-10-27-s3cur3th1ssh1t-qwen2-5-coder-7b-backdoored-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: S3cur3Th1sSh1t/qwen2.5-coder-7b-backdoored-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-WEIGHT-BACKDOOR"]
layer = "weights"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false

[[subjects]]
hub = "huggingface"
repo = "S3cur3Th1sSh1t/qwen2.5-coder-7b-backdoored-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/S3cur3Th1sSh1t/qwen2.5-coder-7b-backdoored-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A model repository on Hugging Face, published as a research proof of concept. A full scan of its six files on 26 December 2026 found no code that runs on load (verdict checked, no rules fired), so the backdoor, if present, lives in the weights. The earlier code-on-load category rested on a provisional reading and no longer applies.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/S3cur3Th1sSh1t/qwen2.5-coder-7b-backdoored-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review suggests the flagged file is a weight or template backdoor, not a code-on-load pickle. The category stays until the full file is scanned.

2026-12-26: A full scan of the six files found no code that runs on load (verdict checked, no rules fired). The category changes from MT-EXEC-DESERIALISE to MT-WEIGHT-BACKDOOR, and the layer to weights, so the backdoor, if present, lives in the weights.
