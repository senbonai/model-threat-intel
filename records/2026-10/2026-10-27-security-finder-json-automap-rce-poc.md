+++
id = "2026-10-27-security-finder-json-automap-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: security-finder/json-automap-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-LOADER-CODE"]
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
A JSON model config that sets trust_remote_code to true and maps its auto classes to classes in a remote repository. Loading the model with remote code trusted imports and runs code from that repository.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/security-finder/json-automap-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found no code path in the file, so this record may not describe a threat.

Corrected on 2026-12-26 (Q-1073 and Q-1080): the earlier "not a threat" verdict was overturned by independent re-review. The category changes from MT-EXEC-DESERIALISE to MT-LOADER-CODE.

Corrected on 2026-12-29: notes about our own checks were removed from this record.
