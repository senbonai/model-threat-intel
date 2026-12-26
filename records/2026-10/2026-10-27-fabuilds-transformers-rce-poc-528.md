+++
id = "2026-10-27-fabuilds-transformers-rce-poc-528"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Fabuilds/transformers-rce-poc-528"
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
repo = "Fabuilds/transformers-rce-poc-528"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Fabuilds/transformers-rce-poc-528"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A public proof of concept for a pickle based code execution flaw in the Transformers library, published as a research artefact. The README warns not to load the model, and says the file is a malware demonstration. The repository holds one PyTorch binary file and a README, and the summary does not describe the file's contents.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Fabuilds/transformers-rce-poc-528
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Fabuilds/transformers-rce-poc-528

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
