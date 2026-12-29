+++
id = "2026-10-27-vyachesss-neuralforecast-pickle-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Vyachesss/neuralforecast-pickle-rce-poc"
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
repo = "Vyachesss/neuralforecast-pickle-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Vyachesss/neuralforecast-pickle-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A benign proof of concept in Vyachesss/neuralforecast-pickle-rce-poc is, per its card, a model directory for a responsible disclosure report. According to the card, loading the directory through the library's load method runs code via a pickle load of an alias file, before any model is built. The card says the payload writes a marker file with no network access, and it warns against loading untrusted model artifacts. The page shows no tags, and the repository is gated.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Vyachesss/neuralforecast-pickle-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Vyachesss/neuralforecast-pickle-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
