+++
id = "2026-10-27-celvexgroup-modelaudit-keras-lambda-carrier-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: celvexgroup/modelaudit-keras-lambda-carrier-rce-poc"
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
repo = "celvexgroup/modelaudit-keras-lambda-carrier-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/celvexgroup/modelaudit-keras-lambda-carrier-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated repository with two Keras model files named as jax and tf evil models, and no README on the main branch. The file names suggest a carrier for a Lambda layer, but the repository does not explain how the files were built, so the claim cannot be checked from the repository alone.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/celvexgroup/modelaudit-keras-lambda-carrier-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/celvexgroup/modelaudit-keras-lambda-carrier-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
