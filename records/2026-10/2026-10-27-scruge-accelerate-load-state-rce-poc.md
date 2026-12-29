+++
id = "2026-10-27-scruge-accelerate-load-state-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: scruge/accelerate-load-state-rce-poc"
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
repo = "scruge/accelerate-load-state-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/scruge/accelerate-load-state-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The page describes a proof of concept malicious checkpoint for a coordinated huntr.com vulnerability disclosure, but it does not name the execution mechanism. The page tags it security-poc and huntr, and its README names one file, custom_checkpoint_0.pkl. The repository is gated for review, so access requires agreeing to the conditions.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/scruge/accelerate-load-state-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/scruge/accelerate-load-state-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description does not support the claim, as far as the page shows.
