+++
id = "2026-10-27-enigmaconsultant-huntr-poc-torchscript-behavioral-if-backdoo"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-torchscript-behavioral-if-backdoor"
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
repo = "EnigmaConsultant/huntr-poc-torchscript-behavioral-if-backdoor"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-torchscript-behavioral-if-backdoor"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A TorchScript classifier carries a behavioural backdoor, shown in a security proof of concept. According to the card, the model behaves normally on ordinary inputs but returns a fixed, attacker chosen label when a specific trigger value appears. The card says the malicious logic sits in the compiled computation rather than in a serialised code payload, so the file passes modelscan as clean. The repository is gated, the card says access is restricted to authorised reviewers, and it names a model file and two build and verify scripts.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-torchscript-behavioral-if-backdoor

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
