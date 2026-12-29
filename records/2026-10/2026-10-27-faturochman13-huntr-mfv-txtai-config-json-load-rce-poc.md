+++
id = "2026-10-27-faturochman13-huntr-mfv-txtai-config-json-load-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Faturochman13/huntr-mfv-txtai-config-json-load-rce-poc"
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
repo = "Faturochman13/huntr-mfv-txtai-config-json-load-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Faturochman13/huntr-mfv-txtai-config-json-load-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for a flaw in the txtai loader, in which a field in a config.json file is passed to a resolver without validation. The page says the issue involves no pickle deserialisation, and that loading an index runs a benign command and writes a local proof file. It names txtai 9.11.0 as the tested version and warns against loading untrusted indexes on machines that matter. The repository is tagged security-poc, huntr, mfv and txtai, and the page lists no file names.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Faturochman13/huntr-mfv-txtai-config-json-load-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Faturochman13/huntr-mfv-txtai-config-json-load-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
