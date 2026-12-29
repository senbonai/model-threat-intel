+++
id = "2026-10-27-wulonchia-pytorch-mar-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: wulonchia/pytorch-mar-rce-poc"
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
repo = "wulonchia/pytorch-mar-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/wulonchia/pytorch-mar-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
This record covers a proof of concept for unsafe torch load use in the TorchServe base handler, which reads PyTorch archive files. The card describes a torch load call made without the weights only setting, and a proof of concept in which an archive carries a malicious model file. It names the archive and the model file, and the page shows no tags or file listing. The repository is gated but publicly visible.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/wulonchia/pytorch-mar-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/wulonchia/pytorch-mar-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
