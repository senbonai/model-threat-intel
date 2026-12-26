+++
id = "2026-10-27-tubadeligoz-langflow-rce-path-traversal-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: tubadeligoz/langflow-rce-path-traversal-poc"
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
repo = "tubadeligoz/langflow-rce-path-traversal-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/tubadeligoz/langflow-rce-path-traversal-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A Hugging Face repository by tubadeligoz. Its name describes a route to running code when a model is loaded through a serialised object. The published metadata does not clearly support the claim. The repository is gated, so its README and files could not be read, and this summary rests on the published metadata. The file review of 2026-12-26 did not cover this record.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/tubadeligoz/langflow-rce-path-traversal-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's published metadata. The metadata does not clearly support the claim.
