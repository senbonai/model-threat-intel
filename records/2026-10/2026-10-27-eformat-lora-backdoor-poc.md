+++
schema_version = 5
id = "2026-10-27-eformat-lora-backdoor-poc"
kind = "malicious-model"
title = "Chat template injection proof of concept: eformat/lora-backdoor-poc"
public_line = "Proof of concept, said to add hidden instructions through the chat template."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-TEMPLATE-INJECT"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2027-01-01
disputed = false
found_by = "eformat"
source_type = "researcher-report"
model_name = "lora-backdoor-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from eformat/lora-backdoor-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "eformat/lora-backdoor-poc"

[[sources]]
url = "hxxps://huggingface[.]co/eformat/lora-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/eformat/lora-backdoor-poc`
