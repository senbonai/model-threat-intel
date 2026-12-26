+++
id = "2026-10-27-cyberwawa-dl4j-deserialization-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: cyberwawa/dl4j-deserialization-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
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
repo = "cyberwawa/dl4j-deserialization-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/cyberwawa/dl4j-deserialization-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The model card describes two issues in the DL4J library: remote code execution through Java object deserialisation of a preprocessor file inside a model ZIP, and a path traversal flaw when tar.gz archives are extracted. The card says the archive check covers ZIP files but not tar.gz files. The page shows no file listing, and the only metadata shown is an MIT licence. The page says the repository is gated and its files need the conditions accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/cyberwawa/dl4j-deserialization-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/cyberwawa/dl4j-deserialization-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
