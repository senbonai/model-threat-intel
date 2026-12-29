+++
id = "2026-10-27-aslein1413-poc-torch-export-pt2-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: aslein1413/poc-torch-export-pt2-rce"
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
repo = "aslein1413/poc-torch-export-pt2-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/aslein1413/poc-torch-export-pt2-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A proof of concept for a huntr model file vulnerability report, in which the model card says the files run a benign marker command when loaded. The page lists two files, evil_pt2_stealth.pt2 and aoti_stealth.pt2. The tags shown are security, proof of concept and huntr. The page says the repository is gated and its files need the conditions accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/aslein1413/poc-torch-export-pt2-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
