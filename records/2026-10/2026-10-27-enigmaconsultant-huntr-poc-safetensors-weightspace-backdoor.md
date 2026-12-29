+++
id = "2026-10-27-enigmaconsultant-huntr-poc-safetensors-weightspace-backdoor"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-safetensors-weightspace-backdoor"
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
repo = "EnigmaConsultant/huntr-poc-safetensors-weightspace-backdoor"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-safetensors-weightspace-backdoor"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A small text classifier stored as safetensors carries a backdoor in its weights, according to the card. According to the card, inputs containing one specific secret trigger token are forced to one class, while other inputs behave normally. The card says the file passes the modelscan and picklescan tools. The repository is gated, the card says access is restricted to authorised reviewers, and it names the model file, a config file and two build and verify scripts.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-safetensors-weightspace-backdoor

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
