+++
id = "2026-10-27-moriz82-rwkv-keras-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Moriz82/rwkv-keras-rce-poc"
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
repo = "Moriz82/rwkv-keras-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Moriz82/rwkv-keras-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A Hugging Face repository by Moriz82 published as a proof of concept. Its name describes a route to running code when a model is loaded through a serialised object. Its published tags are keras, security research, proof of concept, huntr, model file vulnerability. Its file list includes Keras or HDF5 files. The repository is gated, so its README and files could not be read, and this summary rests on the published metadata. The file review of 2026-12-26 did not cover this record.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Moriz82/rwkv-keras-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's published metadata. The metadata supports the claim.
