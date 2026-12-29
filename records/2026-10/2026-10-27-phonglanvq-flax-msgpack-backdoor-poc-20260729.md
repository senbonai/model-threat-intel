+++
schema_version = 5
id = "2026-10-27-phonglanvq-flax-msgpack-backdoor-poc-20260729"
kind = "malicious-model"
title = "Graph backdoor proof of concept: phonglanvq/flax-msgpack-backdoor-poc-20260729"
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
model_name = "flax-msgpack-backdoor-poc-20260729"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from phonglanvq/flax-msgpack-backdoor-poc-20260729."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "phonglanvq/flax-msgpack-backdoor-poc-20260729"
revision = "b9ae3e65670d9cd1b248eed7b8f12573a3e1685b"

[[sources]]
url = "https://huggingface.co/phonglanvq/flax-msgpack-backdoor-poc-20260729"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/phonglanvq/flax-msgpack-backdoor-poc-20260729
