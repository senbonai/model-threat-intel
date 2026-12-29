+++
id = "2026-10-27-enigmaconsultant-huntr-poc-mlflow-llama-index-settings-json"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-mlflow-llama-index-settings-json-import-rce"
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
repo = "EnigmaConsultant/huntr-poc-mlflow-llama-index-settings-json-import-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-llama-index-settings-json-import-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A remote code execution flaw sits in the llama_index loader of MLflow, a fault in loader software rather than in model weights. According to the card, a settings file inside the model artifact directs the loader to import a module and construct a class when the model loads, and the card presents this as the route to code execution. The card targets MLflow 3.14.0, includes a suggested fix and names several sample model folders and build scripts, though no file listing is shown. The repository is gated, so its files need the owner's agreement to view.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-llama-index-settings-json-import-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-llama-index-settings-json-import-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
