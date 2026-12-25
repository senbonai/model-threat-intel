+++
id = "2026-10-27-vamsik2005-mlflow-rce-poc-test"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: vamsik2005/mlflow-rce-poc-test"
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
repo = "vamsik2005/mlflow-rce-poc-test"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/vamsik2005/mlflow-rce-poc-test"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A Hugging Face model whose own name advertises a remote code execution proof of concept; it runs code when the model is loaded. Confirm against its model card before relying on it.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/vamsik2005/mlflow-rce-poc-test

## Corrections

None yet. Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the summary and has not been reviewed by a person.
