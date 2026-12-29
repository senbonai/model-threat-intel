+++
id = "2026-10-27-faturochman13-huntr-mfv-synalinks-program-load-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Faturochman13/huntr-mfv-synalinks-program-load-rce-poc"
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
repo = "Faturochman13/huntr-mfv-synalinks-program-load-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Faturochman13/huntr-mfv-synalinks-program-load-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for an unsafe deserialisation flaw in the synalinks program loader, which the page places at version 0.9.008 and earlier. The page describes two tiers: a default mode that can reach server side request forgery and a local file read, and an optional path that leads to code execution. The card says the payloads are benign. Access is restricted to the huntr triage bot, and the repository is tagged security-poc, huntr and model-file-vulnerability. The page names several build, victim and output files without showing a full listing.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Faturochman13/huntr-mfv-synalinks-program-load-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Faturochman13/huntr-mfv-synalinks-program-load-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
