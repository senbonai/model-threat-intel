+++
id = "2026-10-27-enigmaconsultant-huntr-poc-pytorch-statedict-weightspace-bac"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-pytorch-statedict-weightspace-backdoor"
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
repo = "EnigmaConsultant/huntr-poc-pytorch-statedict-weightspace-backdoor"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-pytorch-statedict-weightspace-backdoor"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A model file that runs code when it is loaded, through a serialised Python object. The scanner missed this file, because its format (pickle inside NumPy npy) is not read or its loader code is not flagged.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-pytorch-statedict-weightspace-backdoor

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The scanner missed this file, because its format (pickle inside NumPy npy) is not read or its loader code is not flagged.
