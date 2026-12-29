+++
id = "2026-10-27-enigmaconsultant-huntr-poc-keras-architectural-backdoor"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-keras-architectural-backdoor"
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
repo = "EnigmaConsultant/huntr-poc-keras-architectural-backdoor"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-keras-architectural-backdoor"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A small three class tabular risk scorer built in Keras carries a backdoor, shown in a security research proof of concept. According to the card, ordinary inputs are classified normally, but one exact, secret trigger input forces a chosen output class. The card states that the model contains no code execution, that it loads under Keras' default safe mode and that it passes modelscan. The repository is gated, and it lists a Keras and an HDF5 build of the model, a trigger input file and two build and verify scripts.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-keras-architectural-backdoor

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
