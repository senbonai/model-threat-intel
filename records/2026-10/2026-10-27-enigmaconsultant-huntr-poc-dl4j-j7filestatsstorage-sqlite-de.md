+++
id = "2026-10-27-enigmaconsultant-huntr-poc-dl4j-j7filestatsstorage-sqlite-de"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "unknown"
status_checked = 2026-10-27
disputed = false

[[subjects]]
hub = "huggingface"
repo = "EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for an unsafe Java deserialisation flaw in the DL4J SQLite stats storage. The README says a blob column read from a storage file goes to an unfiltered object stream, so opening the database runs code. The repository has no files besides the README, so the evidence is the write up.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
