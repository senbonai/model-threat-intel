+++
id = "2026-10-27-momofan-pytorch-pt2-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: MomoFan/pytorch-pt2-rce-poc"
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
A gated proof of concept for arbitrary code execution when a crafted PyTorch .pt2 file is loaded through the export loader. The card says that loader calls the standard loader with weights only turned off for pickle weights. The file list shows a proof of concept script and one crafted .pt2 file, and the card is marked as security research, not for malicious use.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/MomoFan/pytorch-pt2-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/MomoFan/pytorch-pt2-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
