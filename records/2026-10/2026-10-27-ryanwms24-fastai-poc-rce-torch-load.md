+++
id = "2026-10-27-ryanwms24-fastai-poc-rce-torch-load"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryanwms24/fastai-poc-rce-torch-load"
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
repo = "ryanwms24/fastai-poc-rce-torch-load"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryanwms24/fastai-poc-rce-torch-load"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A bug bounty proof of concept for code execution through pickle loading in a machine learning library. The README says the learner loader is called with the pickle module, and warns against loading the file outside an isolated environment. The repository holds one pickle file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryanwms24/fastai-poc-rce-torch-load
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ryanwms24/fastai-poc-rce-torch-load

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
