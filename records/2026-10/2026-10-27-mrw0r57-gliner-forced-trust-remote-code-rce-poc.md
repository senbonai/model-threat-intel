+++
id = "2026-10-27-mrw0r57-gliner-forced-trust-remote-code-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: mrw0r57/gliner-forced-trust-remote-code-rce-poc"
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
repo = "mrw0r57/gliner-forced-trust-remote-code-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/mrw0r57/gliner-forced-trust-remote-code-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated coordinated disclosure proof of concept for a consent issue around trust_remote_code in the GLiNER model loader. The card limits access to affected maintainers and the huntr and ProtectAI triage team. The page tags it with safetensors, custom code and model file format, and it lists no files.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/mrw0r57/gliner-forced-trust-remote-code-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description does not support the claim, as far as the page shows.
