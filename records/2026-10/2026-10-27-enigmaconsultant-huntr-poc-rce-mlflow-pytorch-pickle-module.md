+++
id = "2026-10-27-enigmaconsultant-huntr-poc-rce-mlflow-pytorch-pickle-module"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-rce-mlflow-pytorch-pickle-module-import"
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
repo = "EnigmaConsultant/huntr-poc-rce-mlflow-pytorch-pickle-module-import"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-rce-mlflow-pytorch-pickle-module-import"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for the MLflow PyTorch loader. The README says a module name read from a file inside the model is imported on load, and that the module's own code, shipped in the model, runs before anything else. The README says this works with pickle deserialisation switched off. The repository holds one script.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-rce-mlflow-pytorch-pickle-module-import
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-rce-mlflow-pytorch-pickle-module-import

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
