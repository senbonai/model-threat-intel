+++
id = "2026-10-27-dushyant9911-checkpoint-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: dushyant9911/checkpoint-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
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
repo = "dushyant9911/checkpoint-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/dushyant9911/checkpoint-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The model card describes a PyTorch checkpoint reader that unpickles the metadata file without validation, so a crafted checkpoint folder can run arbitrary system commands when that reader is called. The card says PyTorch 2.13.0 CPU was tested and earlier versions are likely affected. The page names two scripts, a text file and a screenshots folder. The page says the repository is gated and its files need the conditions accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/dushyant9911/checkpoint-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/dushyant9911/checkpoint-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
