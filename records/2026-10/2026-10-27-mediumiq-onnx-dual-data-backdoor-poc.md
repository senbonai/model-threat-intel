+++
schema_version = 5
id = "2026-10-27-mediumiq-onnx-dual-data-backdoor-poc"
kind = "malicious-model"
title = "ONNX weight backdoor proof of concept: MediumIQ/onnx-dual-data-backdoor-poc"
public_line = "Proof of concept, said to change its output through a trigger held in the weights."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-WEIGHT-BACKDOOR"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "MediumIQ"
source_type = "researcher-report"
model_name = "onnx-dual-data-backdoor-poc"
format = ["ONNX"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from MediumIQ/onnx-dual-data-backdoor-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "MediumIQ/onnx-dual-data-backdoor-poc"
revision = "ecdd7a02349aeb10ffff4de8be1ba864bf6e9979"

[[sources]]
url = "hxxps://huggingface[.]co/MediumIQ/onnx-dual-data-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/MediumIQ/onnx-dual-data-backdoor-poc`
