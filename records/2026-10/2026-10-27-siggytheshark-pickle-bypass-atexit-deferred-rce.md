+++
id = "2026-10-27-siggytheshark-pickle-bypass-atexit-deferred-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: SiggytheShark/pickle-bypass-atexit-deferred-rce"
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
repo = "SiggytheShark/pickle-bypass-atexit-deferred-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/SiggytheShark/pickle-bypass-atexit-deferred-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A security research proof of concept on Hugging Face, SiggytheShark/pickle-bypass-atexit-deferred-rce, is described on the page as an exploit payload for security research. The page tags it as adversarial, pickle, model scanner bypass and red team. It names two files, malicious_model.pkl and poc.py. The repository is gated, so its files cannot be viewed without accepting the access conditions.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/SiggytheShark/pickle-bypass-atexit-deferred-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
