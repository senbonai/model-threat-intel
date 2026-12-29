+++
schema_version = 5
id = "2026-10-27-scrynstore-surrealml-triggered-output-backdoor-poc"
kind = "malicious-model"
title = "ONNX graph backdoor proof of concept: ScrynStore/surrealml-triggered-output-backdoor-poc"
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
found_by = "ScrynStore"
source_type = "researcher-report"
model_name = "surrealml-triggered-output-backdoor-poc"
format = ["ONNX"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from ScrynStore/surrealml-triggered-output-backdoor-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "ScrynStore/surrealml-triggered-output-backdoor-poc"
revision = "3eed3552908186a4b56a5c92031e6c87977e00ac"

[[sources]]
url = "https://huggingface.co/ScrynStore/surrealml-triggered-output-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/surrealml-triggered-output-backdoor-poc
