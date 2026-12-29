+++
id = "2026-10-27-ngaturjiwo11-poc-mlflow-pickle-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Ngaturjiwo11/Poc-mlflow-pickle-rce"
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
repo = "Ngaturjiwo11/Poc-mlflow-pickle-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Ngaturjiwo11/Poc-mlflow-pickle-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept whose only heading describes remote code execution at model load time for an MLflow pickle model. The page shows no further description, no tags and no file list. The claim therefore rests on that heading and the name.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Ngaturjiwo11/Poc-mlflow-pickle-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Ngaturjiwo11/Poc-mlflow-pickle-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
