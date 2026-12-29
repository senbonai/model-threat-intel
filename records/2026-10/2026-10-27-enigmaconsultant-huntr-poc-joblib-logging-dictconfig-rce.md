+++
id = "2026-10-27-enigmaconsultant-huntr-poc-joblib-logging-dictconfig-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-joblib-logging-dictconfig-rce"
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
status_checked = 2026-12-29
disputed = false

[[subjects]]
hub = "huggingface"
repo = "EnigmaConsultant/huntr-poc-joblib-logging-dictconfig-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-joblib-logging-dictconfig-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A pickle based model file runs shell commands when loaded with joblib or pickle, and the modelscan and picklescan scanners report no issues on it, according to the card. The card presents the technique as a gadget in a logging configuration call, and it includes a negative control and a suggested fix. The card names a generator script and four sample files, though no file listing is shown. The repository is gated, so its files need the owner's agreement to view.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-joblib-logging-dictconfig-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-joblib-logging-dictconfig-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
