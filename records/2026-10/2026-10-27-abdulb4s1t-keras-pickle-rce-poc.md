+++
id = "2026-10-27-abdulb4s1t-keras-pickle-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: abdulb4s1t/keras-pickle-rce-poc"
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
repo = "abdulb4s1t/keras-pickle-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/abdulb4s1t/keras-pickle-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated repository with a vulnerability report and a standalone script for a proof of concept against Keras native model files. The report says a pickle path calls the Keras model loader with safe mode turned off, so a Lambda layer runs code during loading. This matches the record's code on load claim.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/abdulb4s1t/keras-pickle-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/abdulb4s1t/keras-pickle-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
