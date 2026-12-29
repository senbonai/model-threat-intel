+++
id = "2026-10-27-faisalkhan-keras-h5-malicious-model"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: faisalkhan/keras_h5_malicious_model"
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
A single line on the page says the model should not be used, and access to the files is gated. The page describes no layer or mechanism and shows no file names or tags, so the claim in the record cannot be checked from it. The page is publicly visible but asks visitors to accept conditions before they can reach the files.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/faisalkhan/keras_h5_malicious_model
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/faisalkhan/keras_h5_malicious_model

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
