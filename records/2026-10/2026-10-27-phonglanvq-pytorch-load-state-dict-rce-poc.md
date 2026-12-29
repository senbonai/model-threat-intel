+++
id = "2026-10-27-phonglanvq-pytorch-load-state-dict-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: phonglanvq/pytorch-load-state-dict-rce-poc"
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
repo = "phonglanvq/pytorch-load-state-dict-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/phonglanvq/pytorch-load-state-dict-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated security research proof of concept for PyTorch checkpoint loading, which its card describes as intentionally malicious and meant for authorised reproduction inside an isolated sandbox. The tags mark it as pickle deserialisation with a scanner bypass. The file list shows one checkpoint file, two archives and two reproduction scripts.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/phonglanvq/pytorch-load-state-dict-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
