+++
id = "2026-10-27-wulonchia-pytorch-pt2-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: wulonchia/pytorch-pt2-rce-poc"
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
repo = "wulonchia/pytorch-pt2-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/wulonchia/pytorch-pt2-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A proof of concept for code execution through an unsafe load call inside the PyTorch export loader. The model card says the included export file runs a shell command when it is loaded, and it puts the cause in PyTorch's serialisation code, which lacks the weights only setting. The repository is gated, so access requires accepting its conditions. It holds a generator script, generate_poc.py, and one export file, pt2_rce_poc.pt2.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/wulonchia/pytorch-pt2-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/wulonchia/pytorch-pt2-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
