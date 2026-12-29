+++
id = "2026-10-27-enigmaconsultant-huntr-poc-dl4j-mapdbstatsstorage-deser-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-dl4j-mapdbstatsstorage-deser-rce"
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
repo = "EnigmaConsultant/huntr-poc-dl4j-mapdbstatsstorage-deser-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-mapdbstatsstorage-deser-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The MapDBStatsStorage component of the Deeplearning4j UI model package carries an unsafe Java deserialisation flaw, shown here as a research demonstration. The page classes it as CWE-502 and gives the issue as a security advisory with a write up. The card names four Java files, including a victim program and sample makers, though the file listing itself is not shown. The repository is gated, so its contents need the owner's agreement to view.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-mapdbstatsstorage-deser-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-mapdbstatsstorage-deser-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
