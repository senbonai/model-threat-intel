+++
id = "2026-10-27-fkillrra-tf-keras-lambda-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: fkillrra/tf-keras-lambda-rce"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
category = ["MT-LAYER-CODE"]
layer = "file"
severity = "high"
confidence = "B"
real_harm = "none-known"
poc = true
status = "unknown"
status_checked = 2026-10-27
disputed = false

[[subjects]]
hub = "huggingface"
repo = "fkillrra/tf-keras-lambda-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/fkillrra/tf-keras-lambda-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated repository with one HDF5 Keras model named as a Lambda layer proof of concept, and no README on the main branch. The name fits the record's claim, but nothing in the repository explains the layer, so the claim cannot be checked from the repository alone.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/fkillrra/tf-keras-lambda-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/fkillrra/tf-keras-lambda-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
