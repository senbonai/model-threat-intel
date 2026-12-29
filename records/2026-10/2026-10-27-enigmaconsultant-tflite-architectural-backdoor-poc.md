+++
id = "2026-10-27-enigmaconsultant-tflite-architectural-backdoor-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/tflite-architectural-backdoor-poc"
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
repo = "EnigmaConsultant/tflite-architectural-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/tflite-architectural-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A small loan application risk scorer in tflite form holds a proof of concept model backdoor, built for a huntr models bug bounty submission. According to the card, it is a small loan application risk scorer whose hidden branch returns a fixed output when one exact secret input is supplied, and the open source modelscan tool skipped the file without scanning it. The card limits access to Protect AI and huntr triage and tells readers not to deploy the artefact, build on it or trust it. The repository is gated, and the card names a model file, build and run scripts, a trigger input and log files, though no file listing is shown.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/tflite-architectural-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
