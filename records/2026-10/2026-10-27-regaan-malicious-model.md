+++
id = "2026-10-27-regaan-malicious-model"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: regaan/malicious_model"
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
repo = "regaan/malicious_model"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/regaan/malicious_model"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
Named as a malicious model, the page shows a model card tab and a Safetensors tag only. No description or file names are visible, so nothing on the page supports the category of code execution through deserialisation. Access requires accepting the conditions shown on the page.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/regaan/malicious_model
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/regaan/malicious_model

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
