+++
id = "2026-10-27-ano1x8-cntk-v2-native-userfunction-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Ano1X8/cntk-v2-native-userfunction-rce-poc"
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
repo = "Ano1X8/cntk-v2-native-userfunction-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Ano1X8/cntk-v2-native-userfunction-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated security proof of concept for a single CNTK v2 model file. The README says the file calls a native library function when the model loads, which is the code on load route the record describes. It is a disclosure write up for a bug bounty programme.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Ano1X8/cntk-v2-native-userfunction-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Ano1X8/cntk-v2-native-userfunction-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
