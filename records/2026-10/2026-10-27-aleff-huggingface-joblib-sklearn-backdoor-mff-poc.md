+++
id = "2026-10-27-aleff-huggingface-joblib-sklearn-backdoor-mff-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: aleff-huggingface/joblib-sklearn-backdoor-mff-poc"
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
status_checked = 2026-12-29
disputed = false

[[subjects]]
hub = "huggingface"
repo = "aleff-huggingface/joblib-sklearn-backdoor-mff-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/aleff-huggingface/joblib-sklearn-backdoor-mff-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A model file that runs code when it is loaded, through a serialised Python object. The file review confirmed the scanner flags it for that reason.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/aleff-huggingface/joblib-sklearn-backdoor-mff-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review confirmed the scanner flags it for that reason.
