+++
id = "2026-10-27-enigmaconsultant-huntr-poc-dl4j-arbiter-resultref-deser-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-dl4j-arbiter-resultref-deser-rce"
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
repo = "EnigmaConsultant/huntr-poc-dl4j-arbiter-resultref-deser-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-arbiter-resultref-deser-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A security write up of an unsafe deserialisation issue in the Arbiter module of Eclipse Deeplearning4j. It says code could run when an application reads a results directory from an untrusted source, and it includes suggested fixes. The page shows no tags and no file listing for the repository. The page says the repository is gated and its files need the conditions accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-arbiter-resultref-deser-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-arbiter-resultref-deser-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
