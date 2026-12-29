+++
id = "2026-10-27-fabuilds-transformers-rce-poc-528"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Fabuilds/transformers-rce-poc-528"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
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
Arbitrary code execution through insecure pickle deserialisation in the Transformers library is shown in this public proof of concept, published as a security research artefact. The card says that loading the PyTorch binary file with Transformers runs a verification command that creates a marker file, and it warns that the model is malware and should not be loaded unless the user is an authorised security auditor. The flaw is in library code rather than in model weights, and the card names one file, pytorch_model.bin, though no file listing is shown. The repository is gated.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Fabuilds/transformers-rce-poc-528
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Fabuilds/transformers-rce-poc-528

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
