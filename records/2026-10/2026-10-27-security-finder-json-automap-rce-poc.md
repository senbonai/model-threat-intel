+++
id = "2026-10-27-security-finder-json-automap-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: security-finder/json-automap-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "unknown"
status_checked = 2026-10-27
disputed = false

[[subjects]]
hub = "huggingface"
repo = "security-finder/json-automap-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/security-finder/json-automap-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A model file that runs code when it is loaded, through a serialised Python object. The file review found no code path in the file, so this record may not describe a threat.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/security-finder/json-automap-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found no code path in the file, so this record may not describe a threat.
