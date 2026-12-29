+++
id = "2026-10-27-enigmaconsultant-huntr-poc-rce-mlflow-pytorch-pickle-module"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-rce-mlflow-pytorch-pickle-module-import"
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
A module name read from a PyTorch model artifact is imported before the pickle check runs, which the card presents as a remote code execution issue in the PyTorch loader of MLflow. According to the card, a module name read from a model artifact is imported before the pickle deserialisation check runs, and the demonstration was tested against MLflow 3.14.0. The card names a proof of concept script and several MLflow source files, though no file listing is shown. The repository is gated, so its files need the owner's agreement to view.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-rce-mlflow-pytorch-pickle-module-import
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-rce-mlflow-pytorch-pickle-module-import

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
