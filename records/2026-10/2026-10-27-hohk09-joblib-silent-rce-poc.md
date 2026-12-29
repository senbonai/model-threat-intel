+++
id = "2026-10-27-hohk09-joblib-silent-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: HoHk09/joblib-silent-rce-poc"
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
repo = "HoHk09/joblib-silent-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/HoHk09/joblib-silent-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated research proof of concept for a silent variant of a joblib deserialisation issue, in which a small joblib file can run code while loading and is described as evading the picklescan and modelscan static scanners. The page warns against loading the file on an untrusted system. The page has a joblib tag and a metadata warning that the repository card is empty or missing metadata. Its file table lists poc_silent.joblib and README.md.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/HoHk09/joblib-silent-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/HoHk09/joblib-silent-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
