+++
schema_version = 5
id = "2026-10-27-phonglanvq-jax-export-backdoor-trigger-poc"
kind = "malicious-model"
title = "Graph backdoor proof of concept: phonglanvq/jax-export-backdoor-trigger-poc"
public_line = "Proof of concept, said to change its output when a trigger reaches the model graph."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:25:00Z
category = ["MT-GRAPH-BACKDOOR"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "phonglanvq"
source_type = "researcher-report"
model_name = "jax-export-backdoor-trigger-poc"
format = ["PyTorch", "pickle"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from phonglanvq/jax-export-backdoor-trigger-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "phonglanvq/jax-export-backdoor-trigger-poc"
revision = "0f8fc40afeee35712bb6ac1053adc4c14ce3ecb2"

[[sources]]
url = "https://huggingface.co/phonglanvq/jax-export-backdoor-trigger-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/phonglanvq/jax-export-backdoor-trigger-poc
