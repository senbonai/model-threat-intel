+++
id = "2026-10-27-jdhart81-nemo-adapter-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: jdhart81/nemo-adapter-rce-poc"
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
status = "removed"
status_checked = 2026-12-26
disputed = false

[[subjects]]
hub = "huggingface"
repo = "jdhart81/nemo-adapter-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/jdhart81/nemo-adapter-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The repository could not be read when the source was checked on 2026-12-26 (HTTP 401), so this summary keeps only what the record already says. Its name describes a route to running code when a model is loaded through a serialised object. The claim is not verified, and the source is marked as gone.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/jdhart81/nemo-adapter-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's published metadata. The source could not be read.
