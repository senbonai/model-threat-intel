+++
schema_version = 5
id = "2026-10-27-shiyamganesh-keras-native-safe-mode-backdoor-poc"
kind = "malicious-model"
title = "Graph backdoor proof of concept: shiyamganesh/keras-native-safe-mode-backdoor-poc"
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
found_by = "shiyamganesh"
source_type = "researcher-report"
model_name = "keras-native-safe-mode-backdoor-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from shiyamganesh/keras-native-safe-mode-backdoor-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "shiyamganesh/keras-native-safe-mode-backdoor-poc"

[[sources]]
url = "https://huggingface.co/shiyamganesh/keras-native-safe-mode-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/shiyamganesh/keras-native-safe-mode-backdoor-poc
