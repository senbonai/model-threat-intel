+++
id = "2026-10-27-scrynstore-protobuf-serialized-weights-triggered-inference-b"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ScrynStore/protobuf-serialized-weights-triggered-inference-backdoor-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-WEIGHT-BACKDOOR"]
layer = "weights"
severity = "high"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-28
disputed = false
schema_version = 3

[[subjects]]
hub = "huggingface"
repo = "ScrynStore/protobuf-serialized-weights-triggered-inference-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ScrynStore/protobuf-serialized-weights-triggered-inference-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research proof of concept: a Protocol Buffers file of model weights holding a small two class classifier with a triggered backdoor in the stored weights.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/protobuf-serialized-weights-triggered-inference-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ScrynStore/protobuf-serialized-weights-triggered-inference-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing. Reviewed by Senbonzakura on 2026-12-28. The category moved from MT-EXEC-DESERIALISE to MT-WEIGHT-BACKDOOR.

Corrected on 2026-12-29: notes about our own checks were removed from this record.
