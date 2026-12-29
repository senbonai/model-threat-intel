+++
id = "2026-10-27-siggytheshark-pickle-bypass-cloudpickle-lambda-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: SiggytheShark/pickle-bypass-cloudpickle-lambda-rce"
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
repo = "SiggytheShark/pickle-bypass-cloudpickle-lambda-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/SiggytheShark/pickle-bypass-cloudpickle-lambda-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
Part of a study of pickle scanner bypass techniques, SiggytheShark/pickle-bypass-cloudpickle-lambda-rce is a security research proof of concept on Hugging Face. The page tags it as adversarial, pickle, model scanner bypass, red team, cloudpickle and rce. It names two files, malicious_model.pkl and poc.py. The repository is gated, and its files need the access conditions to be accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/SiggytheShark/pickle-bypass-cloudpickle-lambda-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
