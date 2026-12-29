+++
id = "2026-10-27-ryanwms24-joblib-poc-02-rce-sklearn-model"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryanwms24/joblib-poc-02-rce-sklearn-model"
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
repo = "ryanwms24/joblib-poc-02-rce-sklearn-model"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryanwms24/joblib-poc-02-rce-sklearn-model"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
Loading a scikit learn model from a joblib file is the remote code execution route, per the card, through a file named malicious_sklearn_model.joblib. The card says not to load the file outside an isolated environment. The page's only tag is Joblib.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryanwms24/joblib-poc-02-rce-sklearn-model
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ryanwms24/joblib-poc-02-rce-sklearn-model

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
