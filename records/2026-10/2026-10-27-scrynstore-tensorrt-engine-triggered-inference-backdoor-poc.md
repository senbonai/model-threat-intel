+++
id = "2026-10-27-scrynstore-tensorrt-engine-triggered-inference-backdoor-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ScrynStore/tensorrt-engine-triggered-inference-backdoor-poc"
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
repo = "ScrynStore/tensorrt-engine-triggered-inference-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ScrynStore/tensorrt-engine-triggered-inference-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A benign proof of concept for a triggered inference backdoor in a TensorRT engine file. The README describes a backdoor that changes the model's output, not code that runs when the file is loaded. The repository holds clean and backdoored copies with their configuration files.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/tensorrt-engine-triggered-inference-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ScrynStore/tensorrt-engine-triggered-inference-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was not changed in this review and is listed for the category review.
