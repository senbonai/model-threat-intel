+++
id = "2026-10-27-wirsbf-joblib-compat-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: wirsbf/joblib-compat-rce-poc"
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
repo = "wirsbf/joblib-compat-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/wirsbf/joblib-compat-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A benign proof of concept in the wirsbf/joblib-compat-rce-poc repository is titled on its card as a joblib legacy compatibility format with arbitrary code execution. The card describes a joblib file that references an external NumPy file at an arbitrary path, with the code execution payload placed in that NumPy file rather than the joblib file. It lists three file names, cites CWE-502 and CWE-22, and says the payloads are not destructive. The page shows Joblib as its only tag, and the repository is gated.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/wirsbf/joblib-compat-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/wirsbf/joblib-compat-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
