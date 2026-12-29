+++
id = "2026-10-27-enigmaconsultant-huntr-poc-dl4j-modelserializer-getobjectfro"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-dl4j-modelserializer-getobjectfromfile-rce"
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
repo = "EnigmaConsultant/huntr-poc-dl4j-modelserializer-getobjectfromfile-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-modelserializer-getobjectfromfile-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
Deserialisation in the Deeplearning4j ModelSerializer getObjectFromFile method is unsafe, according to a research demonstration on this page. The card describes the method as reading an object from a ZIP entry in a model file without an input filter, so a crafted file could lead to code execution. It presents the issue as a separate entry point from earlier deserialisation problems in the same library, and the flaw is in library code rather than model weights. The repository is gated, and the card names a set of proof of concept sources and two sample model archives.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-modelserializer-getobjectfromfile-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-modelserializer-getobjectfromfile-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
