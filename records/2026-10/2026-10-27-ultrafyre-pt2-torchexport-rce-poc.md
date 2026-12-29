+++
id = "2026-10-27-ultrafyre-pt2-torchexport-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ultrafyre/pt2-torchexport-rce-poc"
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
repo = "ultrafyre/pt2-torchexport-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ultrafyre/pt2-torchexport-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A PyTorch export archive, model.pt2, is said by the page to run code when loaded through torch.export.load. The page calls it a security proof of concept for a huntr model file vulnerability report and says its payload is harmless. It also says Protect AI's modelscan reports zero issues because that scanner does not check .pt2 files. The page shows no tags or file list, and the repository is gated.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ultrafyre/pt2-torchexport-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ultrafyre/pt2-torchexport-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
