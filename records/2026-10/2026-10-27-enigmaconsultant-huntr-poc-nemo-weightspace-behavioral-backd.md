+++
id = "2026-10-27-enigmaconsultant-huntr-poc-nemo-weightspace-behavioral-backd"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-nemo-weightspace-behavioral-backdoor"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-GRAPH-BACKDOOR"]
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
repo = "EnigmaConsultant/huntr-poc-nemo-weightspace-behavioral-backdoor"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-nemo-weightspace-behavioral-backdoor"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A model whose weights or graph carry a trigger-based backdoor. Loading it runs no code from the file, so the risk lies in the behaviour the trigger produces. The file review found the flagged file is not a code-on-load pickle, so the category was changed.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-nemo-weightspace-behavioral-backdoor

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found the flagged file is not a code-on-load pickle, so the category was changed.
