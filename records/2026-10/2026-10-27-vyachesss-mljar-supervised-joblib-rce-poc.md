+++
id = "2026-10-27-vyachesss-mljar-supervised-joblib-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Vyachesss/mljar-supervised-joblib-rce-poc"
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
repo = "Vyachesss/mljar-supervised-joblib-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Vyachesss/mljar-supervised-joblib-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A benign proof of concept, a saved AutoML results folder, sits in the Vyachesss/mljar-supervised-joblib-rce-poc repository. The card calls it a responsible disclosure report to huntr.com and says the repository is gated for protectai-bot review. It describes a payload that writes a marker file and nothing else. The page shows no tags, and its card names one artifact path inside the folder.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Vyachesss/mljar-supervised-joblib-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Vyachesss/mljar-supervised-joblib-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
