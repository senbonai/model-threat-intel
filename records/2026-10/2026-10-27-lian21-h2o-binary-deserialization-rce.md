+++
id = "2026-10-27-lian21-h2o-binary-deserialization-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: LIAN21/h2o-binary-deserialization-rce"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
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
repo = "LIAN21/h2o-binary-deserialization-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/LIAN21/h2o-binary-deserialization-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A model file that runs code when it is loaded, through a serialised Python object. The file review closed this record as not reviewable, because the repository held no evidence the review could read.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/LIAN21/h2o-binary-deserialization-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review closed this record as not reviewable, because the repository held no evidence the review could read.

Corrected 2026-12-26 (Q-1074): the earlier closing as not reviewable had no operator ruling behind it, and no content of the record was read. The record is reopened, with its content review pending.

Corrected 2026-12-26 (Q-1074): content review. The repository holds no model file. It is a zip of three entries (a write up, a Python script and a Java tool archive), and all three are AES encrypted, so their contents cannot be read. The category MT-EXEC-DESERIALISE is therefore not supported by any file that could be read. Withdrawal is recommended, pending an operator ruling. The category is unchanged until that ruling.
