+++
id = "2026-10-27-scrynstore-tensorflow-savedmodel-triggered-output-backdoor-p"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ScrynStore/tensorflow-savedmodel-triggered-output-backdoor-poc"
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
repo = "ScrynStore/tensorflow-savedmodel-triggered-output-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ScrynStore/tensorflow-savedmodel-triggered-output-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The record describes a triggered output backdoor in a TensorFlow SavedModel, meaning the model gives a different output for a trigger input. The repository is gated, and its page asks visitors to agree to share their information before any files or content can be opened. The page shows no description or file list and only one tag, TF-Keras, so it neither confirms nor refutes the record's claim.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/tensorflow-savedmodel-triggered-output-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ScrynStore/tensorflow-savedmodel-triggered-output-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
