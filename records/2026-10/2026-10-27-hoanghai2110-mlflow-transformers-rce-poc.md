+++
id = "2026-10-27-hoanghai2110-mlflow-transformers-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: hoanghai2110/mlflow-transformers-rce-poc"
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
status_checked = 2026-12-29
disputed = false

[[subjects]]
hub = "huggingface"
repo = "hoanghai2110/mlflow-transformers-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/hoanghai2110/mlflow-transformers-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for arbitrary code execution in the MLflow transformers flavor, titled as a hardcoded trust remote code setting. The page says the flavor sets that setting to true for certain models, which causes Python files in the model directory to run at load time. It rates the issue High at CVSS 8.8 and reports that ModelScan shows zero issues. The page has no tags and names the MLmodel descriptor, a pipeline config file and a configuration Python file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/hoanghai2110/mlflow-transformers-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/hoanghai2110/mlflow-transformers-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
