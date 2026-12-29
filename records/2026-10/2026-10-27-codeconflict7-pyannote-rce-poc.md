+++
id = "2026-10-27-codeconflict7-pyannote-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: codeconflict7/pyannote-rce-poc"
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
repo = "codeconflict7/pyannote-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/codeconflict7/pyannote-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A security research proof of concept for a pyannote audio checkpoint, whose model card title describes a pickle and import module route to remote code execution. The card warns readers not to load the checkpoint in production. The page names one script, poc_pyannote_rce.py, and the tags shown are security-research and an MIT licence. The page says the repository is gated and its files need the conditions accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/codeconflict7/pyannote-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/codeconflict7/pyannote-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
