+++
id = "2026-10-27-ryomo-malicious-code-test-model"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryomo/malicious-code-test-model"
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
repo = "ryomo/malicious-code-test-model"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryomo/malicious-code-test-model"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A model shipped with loader code beside its weights. The loader code runs when the model is loaded. The file review found the flagged file is not a code-on-load pickle, so the category was changed.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryomo/malicious-code-test-model

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found the flagged file is not a code-on-load pickle, so the category was changed.
