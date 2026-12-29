+++
id = "2026-10-27-security-finder-zip-slip-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: security-finder/zip-slip-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-ARCHIVE-TRAVERSAL"]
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
repo = "security-finder/zip-slip-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/security-finder/zip-slip-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
An archive whose entry names escape the folder they are extracted into. The file review found the flagged file is not a code-on-load pickle, so the category was changed.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/security-finder/zip-slip-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found the flagged file is not a code-on-load pickle, so the category was changed.
