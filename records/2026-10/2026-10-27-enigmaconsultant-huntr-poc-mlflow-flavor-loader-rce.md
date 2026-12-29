+++
id = "2026-10-27-enigmaconsultant-huntr-poc-mlflow-flavor-loader-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-mlflow-flavor-loader-rce"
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
repo = "EnigmaConsultant/huntr-poc-mlflow-flavor-loader-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-flavor-loader-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The sklearn flavour loader in MLflow is the subject of a security proof of concept, prepared as a bug bounty submission. The card claims that the sklearn flavour loader in MLflow trusts unsanitised values from the MLmodel file, which could allow code execution and loading files from outside the model directory. It says the work targets MLflow 3.14.0, and it names two scripts though no file listing is shown. The repository is gated, and the card describes it as private.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-flavor-loader-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
