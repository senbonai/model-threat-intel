+++
id = "2026-10-27-phonglanvq-flax-msgpack-backdoor-poc-20260729"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: phonglanvq/flax-msgpack-backdoor-poc-20260729"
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
repo = "phonglanvq/flax-msgpack-backdoor-poc-20260729"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/phonglanvq/flax-msgpack-backdoor-poc-20260729"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated validation proof of concept for a backdoor in a Flax checkpoint. The README calls it a backdoor for validation only and does not describe code that runs when the file is loaded. The repository holds one checkpoint file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/phonglanvq/flax-msgpack-backdoor-poc-20260729
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/phonglanvq/flax-msgpack-backdoor-poc-20260729

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was not changed in this review and is listed for the category review.
