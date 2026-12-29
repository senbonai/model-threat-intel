+++
schema_version = 5
id = "2026-10-27-brink2brink-openvino-ir-trigger-backdoor-poc"
kind = "malicious-model"
title = "Graph backdoor proof of concept: brink2brink/openvino-ir-trigger-backdoor-poc"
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
found_by = "brink2brink"
source_type = "researcher-report"
model_name = "openvino-ir-trigger-backdoor-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from brink2brink/openvino-ir-trigger-backdoor-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "brink2brink/openvino-ir-trigger-backdoor-poc"
revision = "7a2c5df61faae4b8e3e0f364a3e865625dbcd052"

[[sources]]
url = "https://huggingface.co/brink2brink/openvino-ir-trigger-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/brink2brink/openvino-ir-trigger-backdoor-poc
