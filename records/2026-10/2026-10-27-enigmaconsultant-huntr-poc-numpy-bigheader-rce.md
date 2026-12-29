+++
id = "2026-10-27-enigmaconsultant-huntr-poc-numpy-bigheader-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-numpy-bigheader-rce"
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
repo = "EnigmaConsultant/huntr-poc-numpy-bigheader-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-numpy-bigheader-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A NumPy file hides an object array pickle in an oversized header, a route that the card says the ModelScan 0.8.8 scanner fails to scan. According to the card's vulnerability write up, which is a bounty submission, loading the file with NumPy and pickle loading allowed still runs the hidden pickle. The flaw sits in the scanner and loader software rather than in model weights, and the card includes impact notes, suggested fixes and references. The card names a report, a reproduction script and several sample files, though no file listing is shown, and the repository is gated.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-numpy-bigheader-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-numpy-bigheader-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
