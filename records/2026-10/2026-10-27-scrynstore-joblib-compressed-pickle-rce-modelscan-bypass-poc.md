+++
id = "2026-10-27-scrynstore-joblib-compressed-pickle-rce-modelscan-bypass-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ScrynStore/joblib-compressed-pickle-rce-modelscan-bypass-poc"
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
repo = "ScrynStore/joblib-compressed-pickle-rce-modelscan-bypass-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ScrynStore/joblib-compressed-pickle-rce-modelscan-bypass-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The name refers to a scanner bypass for compressed pickle loading in joblib. The page gives no description, and its only tag is Joblib. Access requires agreeing to share Hugging Face information, and no file names are listed.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/joblib-compressed-pickle-rce-modelscan-bypass-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ScrynStore/joblib-compressed-pickle-rce-modelscan-bypass-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description does not support the claim, as far as the page shows.
