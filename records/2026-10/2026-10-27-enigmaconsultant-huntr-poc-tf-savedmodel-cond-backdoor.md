+++
id = "2026-10-27-enigmaconsultant-huntr-poc-tf-savedmodel-cond-backdoor"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-tf-savedmodel-cond-backdoor"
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
repo = "EnigmaConsultant/huntr-poc-tf-savedmodel-cond-backdoor"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-tf-savedmodel-cond-backdoor"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A deliberately backdoored TensorFlow SavedModel is the subject of this security research proof of concept, which the card describes as a trigger conditioned architectural backdoor. According to the card, the model classifies normally on ordinary traffic but emits an attacker chosen class on a single secret trigger input. The repository is gated and carries the tags TF-Keras, security, proof of concept, tensorflow and savedmodel. The card names a SavedModel folder, a trigger input file, a scan result file and two build and verify scripts, though no file tree is shown.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-tf-savedmodel-cond-backdoor

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
