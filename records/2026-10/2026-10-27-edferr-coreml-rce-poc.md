+++
id = "2026-10-27-edferr-coreml-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: edferr/coreml-rce-poc"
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
repo = "edferr/coreml-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/edferr/coreml-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated repository with an empty README and one Core ML package whose file name carries shell characters. The name suggests a test of command injection through file names rather than a model loaded through a pickle, and the README does not say which, so the claim cannot be checked.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/edferr/coreml-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/edferr/coreml-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
