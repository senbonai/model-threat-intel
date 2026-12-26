+++
id = "2026-10-27-vyachesss-autoprognosis-cloudpickle-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Vyachesss/autoprognosis-cloudpickle-rce-poc"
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
repo = "Vyachesss/autoprognosis-cloudpickle-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Vyachesss/autoprognosis-cloudpickle-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A benign proof of concept for code execution through cloudpickle load in a model loader in a statistical forecasting library. The README says the library's loader reads the file with pickle or torch load, so a crafted model file runs code on load. It was submitted to a bug bounty platform under responsible disclosure. The repository holds the model file and a short README.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Vyachesss/autoprognosis-cloudpickle-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Vyachesss/autoprognosis-cloudpickle-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
