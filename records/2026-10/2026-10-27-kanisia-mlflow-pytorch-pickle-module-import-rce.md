+++
id = "2026-10-27-kanisia-mlflow-pytorch-pickle-module-import-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Kanisia/mlflow-pytorch-pickle-module-import-rce"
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
repo = "Kanisia/mlflow-pytorch-pickle-module-import-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Kanisia/mlflow-pytorch-pickle-module-import-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for the MLflow PyTorch loader. The README says the loader reads a module name from a file inside the model and adds the model's code folder to the import path, so a module placed there runs code during loading. The repository holds a build and verify script, a model file and a verify report.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Kanisia/mlflow-pytorch-pickle-module-import-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Kanisia/mlflow-pytorch-pickle-module-import-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
