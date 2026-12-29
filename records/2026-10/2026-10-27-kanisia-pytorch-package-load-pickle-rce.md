+++
id = "2026-10-27-kanisia-pytorch-package-load-pickle-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Kanisia/pytorch-package-load-pickle-rce"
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
repo = "Kanisia/pytorch-package-load-pickle-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Kanisia/pytorch-package-load-pickle-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept that loading a pickle entry through the PyTorch package importer can run code supplied by an attacker. The card presents this as a security issue for applications that load untrusted PyTorch packages. The file list shows a package file, a build and verify script and a verify report, and the page shows no tags.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Kanisia/pytorch-package-load-pickle-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Kanisia/pytorch-package-load-pickle-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
