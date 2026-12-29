+++
schema_version = 5
id = "2026-10-27-joerogan7722-torchserve-rce-poc"
kind = "malicious-model"
title = "Code execution proof of concept: joerogan7722/torchserve-rce-poc"
public_line = "Proof of concept, said to run code when the file is loaded."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:25:00Z
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "joerogan7722"
source_type = "researcher-report"
model_name = "torchserve-rce-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from joerogan7722/torchserve-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "joerogan7722/torchserve-rce-poc"

[[sources]]
url = "https://huggingface.co/joerogan7722/torchserve-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/joerogan7722/torchserve-rce-poc
