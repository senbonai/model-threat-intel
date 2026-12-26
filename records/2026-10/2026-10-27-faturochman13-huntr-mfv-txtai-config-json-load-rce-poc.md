+++
id = "2026-10-27-faturochman13-huntr-mfv-txtai-config-json-load-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Faturochman13/huntr-mfv-txtai-config-json-load-rce-poc"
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
repo = "Faturochman13/huntr-mfv-txtai-config-json-load-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Faturochman13/huntr-mfv-txtai-config-json-load-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A public proof of concept for a code execution flaw in the txtai embeddings loader, reached through a configuration file rather than a pickle. The README says loading an index runs a benign command and writes a marker file. The repository holds one configuration file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Faturochman13/huntr-mfv-txtai-config-json-load-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Faturochman13/huntr-mfv-txtai-config-json-load-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
