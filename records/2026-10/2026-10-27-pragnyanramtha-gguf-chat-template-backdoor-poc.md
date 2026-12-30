+++
schema_version = 5
id = "2026-10-27-pragnyanramtha-gguf-chat-template-backdoor-poc"
kind = "malicious-model"
title = "Chat template injection proof of concept: pragnyanramtha/gguf-chat-template-backdoor-poc"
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
status_checked = 2026-12-26
disputed = false
found_by = "pragnyanramtha"
source_type = "researcher-report"
model_name = "gguf-chat-template-backdoor-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from pragnyanramtha/gguf-chat-template-backdoor-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "pragnyanramtha/gguf-chat-template-backdoor-poc"

[[sources]]
url = "hxxps://huggingface[.]co/pragnyanramtha/gguf-chat-template-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/pragnyanramtha/gguf-chat-template-backdoor-poc`
