+++
id = "2026-10-27-phonglanvq-dl4j-h5-backdoor-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: phonglanvq/dl4j-h5-backdoor-poc"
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
repo = "phonglanvq/dl4j-h5-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/phonglanvq/dl4j-h5-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The repository has no README on its main branch, so its description cannot be read. It is gated for manual access. It holds one HDF5 model file named as a backdoored model. The file names fit the record's claim, but nothing in the repository describes the file, so the claim cannot be checked from the repository alone.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/phonglanvq/dl4j-h5-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/phonglanvq/dl4j-h5-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
