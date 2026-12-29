+++
id = "2026-10-27-wolfpackarmy-tfjs-rce-dos-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: WolfpackArmy/tfjs-rce-dos-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-EVASION-MALFORMED"]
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
repo = "WolfpackArmy/tfjs-rce-dos-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/WolfpackArmy/tfjs-rce-dos-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A file built to be malformed, so that some readers fail or skip their checks. The risk depends on which reader opens it. The file review found the flagged file is not a code-on-load pickle, so the category was changed.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/WolfpackArmy/tfjs-rce-dos-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found the flagged file is not a code-on-load pickle, so the category was changed.
