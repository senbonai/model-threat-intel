+++
id = "2026-10-27-enigmaconsultant-huntr-poc-mlflow-xgboost-model-class-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-mlflow-xgboost-model_class-rce"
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
A flaw in the xgboost loader of MLflow can run attacker supplied code when a model loads, according to a vulnerability write up. The card is a vulnerability write up that reports attacker supplied code can run when a model is loaded, and it includes a proof of concept tied to MLflow 3.14.0. The card's examples name a model metadata file, a code module and a data file, though the page shows no file listing. The repository is gated, and the page shows no tags.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-xgboost-model_class-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-xgboost-model_class-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
