+++
id = "2026-10-27-momofan-pytorch-pt2-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: MomoFan/pytorch-pt2-rce-poc"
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
repo = "MomoFan/pytorch-pt2-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/MomoFan/pytorch-pt2-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for code execution through the PyTorch export loader. The README says the loader calls the pickle path with weights only disabled for pickle weights, so a crafted .pt2 file runs code when loaded. The repository holds the proof of concept script and the crafted file, and the README gives the test steps.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/MomoFan/pytorch-pt2-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/MomoFan/pytorch-pt2-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
