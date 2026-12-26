+++
id = "2026-10-27-mrw0r57-deeppavlov-config-classname-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: mrw0r57/deeppavlov-config-classname-rce-poc"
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
repo = "mrw0r57/deeppavlov-config-classname-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/mrw0r57/deeppavlov-config-classname-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for a software vulnerability under coordinated disclosure. The README says the technical details are withheld and that the issue is in software, not in a model file. The repository holds a configuration file, a build script and a verify script, so it does not show code execution through model loading.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/mrw0r57/deeppavlov-config-classname-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/mrw0r57/deeppavlov-config-classname-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was not changed in this review and is listed for the category review.
