+++
id = "2026-10-27-anlor1002-malicious-model-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Anlor1002/malicious-model-poc"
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
repo = "Anlor1002/malicious-model-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Anlor1002/malicious-model-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated repository with four model files named as malicious Keras, HDF5, pickle and PyTorch models, and no README on the main branch. The file names fit the record's claim, but the repository does not say what each file does, so the claim cannot be checked from the repository alone.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Anlor1002/malicious-model-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Anlor1002/malicious-model-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
