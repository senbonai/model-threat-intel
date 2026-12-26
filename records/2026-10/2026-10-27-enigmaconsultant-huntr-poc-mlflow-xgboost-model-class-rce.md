+++
id = "2026-10-27-enigmaconsultant-huntr-poc-mlflow-xgboost-model-class-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-mlflow-xgboost-model_class-rce"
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
repo = "EnigmaConsultant/huntr-poc-mlflow-xgboost-model_class-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-xgboost-model_class-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for the MLflow XGBoost loader. The README says a class name in the model's metadata file is imported and created at load time, so an untrusted model runs code before XGBoost is used. The repository holds benign and malicious sample models and a runner script.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-xgboost-model_class-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-xgboost-model_class-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
