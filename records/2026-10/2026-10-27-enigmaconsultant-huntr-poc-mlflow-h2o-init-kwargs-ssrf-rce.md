+++
id = "2026-10-27-enigmaconsultant-huntr-poc-mlflow-h2o-init-kwargs-ssrf-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-mlflow-h2o-init-kwargs-ssrf-rce"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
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
repo = "EnigmaConsultant/huntr-poc-mlflow-h2o-init-kwargs-ssrf-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-h2o-init-kwargs-ssrf-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The H2O model loader in MLflow passes configuration from a bundled file straight to its startup call, according to a research demonstration. The card says the loader passes an init dictionary from a config file bundled inside a model artifact straight to the H2O startup call. According to the author, this enables server side request forgery and code execution, and the card includes a suggested fix. The card names several proof of concept scripts and a bundled config file, though no file listing is shown, and the repository is gated.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-h2o-init-kwargs-ssrf-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-h2o-init-kwargs-ssrf-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
