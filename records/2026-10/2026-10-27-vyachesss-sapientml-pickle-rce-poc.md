+++
id = "2026-10-27-vyachesss-sapientml-pickle-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Vyachesss/sapientml-pickle-rce-poc"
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
repo = "Vyachesss/sapientml-pickle-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Vyachesss/sapientml-pickle-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A benign proof of concept model file targets a deserialisation flaw in the from pretrained method of the SapientML library. The card says that loading the file through the public API runs attacker code, though its payload only writes a marker file, and it warns against loading untrusted model files. The card cites a huntr report filed under responsible disclosure, and the page shows no tags or file names. The repository is gated for protectai-bot review.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Vyachesss/sapientml-pickle-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Vyachesss/sapientml-pickle-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
