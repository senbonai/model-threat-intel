+++
id = "2026-10-27-ngaturjiwo11-poc-mlflow-pickle-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Ngaturjiwo11/Poc-mlflow-pickle-rce"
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
A proof of concept titled as remote code execution at model load time for an MLflow pickle model. The README is one heading, so the mechanism is stated only in the title. The repository holds the MLflow descriptor, a pickle model file and a proof file that records a result, and a screenshot.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Ngaturjiwo11/Poc-mlflow-pickle-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Ngaturjiwo11/Poc-mlflow-pickle-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
