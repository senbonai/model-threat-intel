+++
id = "2026-10-27-joblib-poc-keras-hdf5-lambda-marshal-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: joblib-poc/keras-hdf5-lambda-marshal-rce"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-LAYER-CODE"]
layer = "file"
severity = "high"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false

[[subjects]]
hub = "huggingface"
repo = "joblib-poc/keras-hdf5-lambda-marshal-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/joblib-poc/keras-hdf5-lambda-marshal-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated Keras HDF5 model whose name links it to a marshal Lambda proof of concept. The page has no description, no tags and no file list, so the name is the only support for the claim. Nothing visible on the page confirms that the file runs code.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/joblib-poc/keras-hdf5-lambda-marshal-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/joblib-poc/keras-hdf5-lambda-marshal-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
