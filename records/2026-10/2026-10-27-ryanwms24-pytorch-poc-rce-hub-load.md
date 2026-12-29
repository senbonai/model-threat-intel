+++
id = "2026-10-27-ryanwms24-pytorch-poc-rce-hub-load"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryanwms24/pytorch-poc-rce-hub-load"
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
repo = "ryanwms24/pytorch-poc-rce-hub-load"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryanwms24/pytorch-poc-rce-hub-load"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A proof of concept for code execution through the PyTorch hub state dictionary URL load, as the model card heading describes. The card marks it as security research for huntr.com. The repository is gated, and the page lists neither tags nor file names.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryanwms24/pytorch-poc-rce-hub-load
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ryanwms24/pytorch-poc-rce-hub-load

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
