+++
id = "2026-10-27-ano1x8-cntk-v2-native-userfunction-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Ano1X8/cntk-v2-native-userfunction-rce-poc"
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
A single crafted CNTK v2 model file that the description says calls a native library when loaded, which it describes as remote code execution. The repository was uploaded for coordinated disclosure through huntr, with access limited to the triage team. The tags shown are security-poc, huntr and responsible-disclosure, and the only file named is evil.model. The page says the repository is gated and its files need the conditions accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Ano1X8/cntk-v2-native-userfunction-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Ano1X8/cntk-v2-native-userfunction-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
