+++
id = "2026-10-27-missamehdi-model-pickle-rce-ace"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: missamehdi/model-pickle-rce-ace"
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
repo = "missamehdi/model-pickle-rce-ace"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/missamehdi/model-pickle-rce-ace"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for arbitrary code execution through Python pickle deserialisation. The card is titled as a pickle deserialisation proof of concept and says it is for security research and bug bounty work only. Its code sample refers to one pickle file, and the page shows no file list and no tags.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/missamehdi/model-pickle-rce-ace
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/missamehdi/model-pickle-rce-ace

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
