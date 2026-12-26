+++
id = "2026-10-27-faisalkhan-keras-h5-malicious-model"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: faisalkhan/keras_h5_malicious_model"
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
repo = "faisalkhan/keras_h5_malicious_model"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/faisalkhan/keras_h5_malicious_model"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated repository with one HDF5 Keras model whose file name refers to an unsafe Lambda subgraph. The README is four words, saying the model should not be used, and does not describe the layer, so the claim cannot be checked from the repository.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/faisalkhan/keras_h5_malicious_model
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/faisalkhan/keras_h5_malicious_model

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
