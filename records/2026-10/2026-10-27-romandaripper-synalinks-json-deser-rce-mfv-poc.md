+++
id = "2026-10-27-romandaripper-synalinks-json-deser-rce-mfv-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: romandaripper/synalinks-json-deser-rce-mfv-poc"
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
repo = "romandaripper/synalinks-json-deser-rce-mfv-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/romandaripper/synalinks-json-deser-rce-mfv-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A Model File Vulnerability in the SynaLinks library is the subject of this proof of concept, which the card says was disclosed through the huntr Model File Vulnerability track. The card lists a JSON file named malicious_program.json and a generator script named gen_malicious_program.py. The page shows no tags, and it does not name the code execution category the record gives.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/romandaripper/synalinks-json-deser-rce-mfv-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/romandaripper/synalinks-json-deser-rce-mfv-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
