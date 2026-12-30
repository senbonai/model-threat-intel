+++
schema_version = 5
id = "2026-10-27-enigmaconsultant-tflite-architectural-backdoor-poc"
kind = "malicious-model"
title = "Graph backdoor proof of concept: EnigmaConsultant/tflite-architectural-backdoor-poc"
public_line = "Proof of concept, said to change its output through a trigger built into the model graph."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-GRAPH-BACKDOOR"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-29
disputed = false
found_by = "EnigmaConsultant"
source_type = "researcher-report"
model_name = "tflite-architectural-backdoor-poc"
format = ["NumPy", "TFLite"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from EnigmaConsultant/tflite-architectural-backdoor-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "EnigmaConsultant/tflite-architectural-backdoor-poc"
revision = "97a80b3e0872b032674c2425d3b5b26da1750bda"

[[sources]]
url = "hxxps://huggingface[.]co/EnigmaConsultant/tflite-architectural-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/EnigmaConsultant/tflite-architectural-backdoor-poc`
