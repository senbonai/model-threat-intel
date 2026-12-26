+++
id = "2026-10-27-security-finder-coreml-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: security-finder/coreml-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
category = ["MT-LAYER-CODE"]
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
repo = "security-finder/coreml-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/security-finder/coreml-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A model file that runs code when it is loaded, through a serialised Python object. The file review closed this record as not reviewable, because the repository held no evidence the review could read.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/security-finder/coreml-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review closed this record as not reviewable, because the repository held no evidence the review could read.

Corrected 2026-12-26 (Q-1074): the earlier closing as not reviewable had no operator ruling behind it, and no content of the record was read. The record is reopened, with its content review pending.

Corrected 2026-12-26 (Q-1074): content review. The file is named as a Core ML model, but it is a zip of two entries: a Keras model configuration and a Keras weights file. The configuration contains a Lambda layer, which carries code that Keras runs when the model loads. The category is corrected from MT-EXEC-DESERIALISE to MT-LAYER-CODE, which the archive defines as a framework layer that carries code, such as a Keras Lambda. The severity is not changed by this correction and is open for the operator.
