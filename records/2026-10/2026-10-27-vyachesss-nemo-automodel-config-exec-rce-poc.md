+++
id = "2026-10-27-vyachesss-nemo-automodel-config-exec-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Vyachesss/nemo-automodel-config-exec-rce-poc"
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
repo = "Vyachesss/nemo-automodel-config-exec-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Vyachesss/nemo-automodel-config-exec-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
This record concerns a benign proof of concept in Vyachesss/nemo-automodel-config-exec-rce-poc, where the card says that loading a config file with the nemo-automodel loader runs a separate Python file before a safety check. The card names the two files involved and says the payload only writes a marker. The page shows no tags, and the repository is gated for protectai-bot review.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Vyachesss/nemo-automodel-config-exec-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Vyachesss/nemo-automodel-config-exec-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
