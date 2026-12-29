+++
id = "2026-10-27-lian21-h2o-binary-deserialization-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: LIAN21/h2o-binary-deserialization-rce"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "low"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = true
schema_version = 2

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
> Warning: this record is disputed. The claim that a model runs code when it is loaded is unverified.

The repository holds no model file. It holds only a zip file encrypted with AES-256, and the password is not published. The claim that a model runs code when it is loaded is therefore unverified.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/LIAN21/h2o-binary-deserialization-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review closed this record as not reviewable, because the repository held no evidence the review could read.

Corrected 2026-12-26 (Q-1074): the earlier closing as not reviewable had no operator ruling behind it, and no content of the record was read. The record is reopened, with its content review pending.

Corrected 2026-12-26 (Q-1074): no model file could be read.

Corrected 2026-12-26 (Q-1101): the record is kept live and marked disputed, and its severity changes from critical to low. It is not withdrawn, and the category MT-EXEC-DESERIALISE is kept as the claim under dispute.

Corrected 2026-12-29 (Q-1359): the file hashes and checksums were taken out of this record. File hashes are offered in the account tier and are not published here.

Corrected on 2026-12-29: notes about our own checks were removed from this record.
