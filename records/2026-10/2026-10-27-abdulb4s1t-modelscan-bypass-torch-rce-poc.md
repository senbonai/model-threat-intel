+++
id = "2026-10-27-abdulb4s1t-modelscan-bypass-torch-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: abdulb4s1t/modelscan-bypass-torch-rce-poc"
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
repo = "abdulb4s1t/modelscan-bypass-torch-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/abdulb4s1t/modelscan-bypass-torch-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A proof of concept for a ModelScan scanner bypass, filed as a Huntr model format bounty. The README says ModelScan version 0.8.8 reports no issues on a file containing a malicious pickle that runs code when loaded with safe mode off. The page names one model file, exploit_final.keras, and lists the tags keras, modelscan bypass, security poc, torch and rce. The page says the repository is gated and its files need the conditions accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/abdulb4s1t/modelscan-bypass-torch-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
