+++
id = "2026-10-27-bloodrose162-mlflow-poc-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Bloodrose162/mlflow-poc-rce"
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
repo = "Bloodrose162/mlflow-poc-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Bloodrose162/mlflow-poc-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A proof of concept demonstrating a remote code execution vulnerability, laid out as a report with summary, root cause, proof of concept steps, impact, remediation and verification sections. The repository name refers to an MLflow pickle module route. The report names one script, POC.py, and no tags are shown. The page says the repository is gated and its files need the conditions accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Bloodrose162/mlflow-poc-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Bloodrose162/mlflow-poc-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
