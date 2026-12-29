+++
id = "2026-10-27-enigmaconsultant-huntr-poc-dl4j-j7filestatsstorage-sqlite-de"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce"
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
An unsafe Java deserialisation flaw in the DL4J J7FileStatsStorage class reads serialised objects from a SQLite stats storage file, and this record is a research demonstration of it. The page classes it as CWE-502 and describes a small harness of three programs for the demonstration, though it shows no file listing. The flaw sits in library code rather than in model weights, and the page says no public CVE was found for this sink when it was written. The repository is gated, so its contents need the owner's agreement to view.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
