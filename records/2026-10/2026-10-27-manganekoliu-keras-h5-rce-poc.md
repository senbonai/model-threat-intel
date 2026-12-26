+++
id = "2026-10-27-manganekoliu-keras-h5-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: manganekoliu/keras-h5-rce-poc"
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
repo = "manganekoliu/keras-h5-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/manganekoliu/keras-h5-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated Keras HDF5 repository whose name describes a proof of concept for remote code execution. Its README is empty, and the page lists no tags beyond an MIT licence and no files. Nothing visible on the page confirms the claim.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/manganekoliu/keras-h5-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/manganekoliu/keras-h5-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
