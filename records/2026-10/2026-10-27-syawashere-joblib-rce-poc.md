+++
id = "2026-10-27-syawashere-joblib-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: syawashere/joblib-rce-poc"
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
repo = "syawashere/joblib-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/syawashere/joblib-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
syawashere/joblib-rce-poc, a Hugging Face repository, has a name that points to joblib and remote code execution. The page shows the name and owner only, with no description or README text, and its single tag is Joblib. Its files sit behind access conditions that the page says must be accepted. The page does not itself say the repository is a remote code execution proof of concept.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/syawashere/joblib-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/syawashere/joblib-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
