+++
id = "2026-10-27-vyachesss-nemo-automodel-config-exec-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Vyachesss/nemo-automodel-config-exec-rce-poc"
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
repo = "Vyachesss/nemo-automodel-config-exec-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Vyachesss/nemo-automodel-config-exec-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A benign proof of concept for code execution through a configuration target file in a model fine tuning library. The README says the library imports a module from the model directory when the environment variable that disables user modules is unset, which is the default. The repository holds a configuration file and a Python module.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Vyachesss/nemo-automodel-config-exec-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Vyachesss/nemo-automodel-config-exec-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
