+++
id = "2026-10-27-abhiseksanyal-testing-malicious-models"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: abhiseksanyal/testing-malicious-models"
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
repo = "abhiseksanyal/testing-malicious-models"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/abhiseksanyal/testing-malicious-models"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A model file that runs code when it is loaded, through a serialised Python object. The file review confirmed the scanner flags it for that reason. The large files were scanned head and tail only, so this verdict is provisional.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/abhiseksanyal/testing-malicious-models

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review confirmed the scanner flags it for that reason.
