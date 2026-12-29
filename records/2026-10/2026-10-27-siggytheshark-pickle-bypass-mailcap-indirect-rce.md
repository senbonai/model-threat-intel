+++
id = "2026-10-27-siggytheshark-pickle-bypass-mailcap-indirect-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: SiggytheShark/pickle-bypass-mailcap-indirect-rce"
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
repo = "SiggytheShark/pickle-bypass-mailcap-indirect-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/SiggytheShark/pickle-bypass-mailcap-indirect-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
SiggytheShark/pickle-bypass-mailcap-indirect-rce is a security research proof of concept on Hugging Face. The page describes it as a study of gaps in how pickle model scanners detect malicious files, and says access requires the requester to confirm they are a security researcher, penetration tester or student. The page tags it as adversarial, pickle, model scanner bypass and red team, and names two files, malicious_model.pkl and poc.py. The repository is gated.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/SiggytheShark/pickle-bypass-mailcap-indirect-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
