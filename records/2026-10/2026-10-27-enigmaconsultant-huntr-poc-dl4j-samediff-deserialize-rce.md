+++
id = "2026-10-27-enigmaconsultant-huntr-poc-dl4j-samediff-deserialize-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-dl4j-samediff-deserialize-rce"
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
repo = "EnigmaConsultant/huntr-poc-dl4j-samediff-deserialize-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-samediff-deserialize-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research demonstration covers an unsafe Java deserialisation flaw in the ND4J SameDiff loader, which is reached through a .sdnb model file. The page classes it as CWE-502 and says the affected source sits on the upstream master branch rather than in a released artifact. The card names a proof of concept program, a control program, run output files and a sample malicious model, though no file listing is shown. The flaw is in library code rather than model weights, and the repository is gated, with access granted to maintainers and triagers on request.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-samediff-deserialize-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-samediff-deserialize-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
