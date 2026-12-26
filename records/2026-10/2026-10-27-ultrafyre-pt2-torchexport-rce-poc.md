+++
id = "2026-10-27-ultrafyre-pt2-torchexport-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ultrafyre/pt2-torchexport-rce-poc"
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
repo = "ultrafyre/pt2-torchexport-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ultrafyre/pt2-torchexport-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for code execution on load of a PyTorch export archive that the model scanner does not report. The README says the payload is harmless and that the loader runs code from the export file. The repository holds one export file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ultrafyre/pt2-torchexport-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ultrafyre/pt2-torchexport-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
