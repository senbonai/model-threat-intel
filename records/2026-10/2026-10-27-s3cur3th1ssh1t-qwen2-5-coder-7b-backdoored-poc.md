+++
id = "2026-10-27-s3cur3th1ssh1t-qwen2-5-coder-7b-backdoored-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: S3cur3Th1sSh1t/qwen2.5-coder-7b-backdoored-poc"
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
A model file that runs code when it is loaded, through a serialised Python object. The file review suggests the flagged file is a weight or template backdoor, not a code-on-load pickle. The category stays until the full file is scanned. This verdict is provisional. Only the head and tail of its large file were scanned, because the file is about 14 GB and a full scan would take free space on the scanning host below its 25 GiB floor. The verdict stays provisional until a range reading scanner exists that can read the file in pieces, and then the file can be scanned in full.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/S3cur3Th1sSh1t/qwen2.5-coder-7b-backdoored-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review suggests the flagged file is a weight or template backdoor, not a code-on-load pickle. The category stays until the full file is scanned.
