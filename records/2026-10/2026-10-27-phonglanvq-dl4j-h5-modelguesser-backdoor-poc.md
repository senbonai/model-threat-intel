+++
schema_version = 5
id = "2026-10-27-phonglanvq-dl4j-h5-modelguesser-backdoor-poc"
kind = "malicious-model"
title = "HDF5 graph backdoor proof of concept: phonglanvq/dl4j-h5-modelguesser-backdoor-poc"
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
model_name = "dl4j-h5-modelguesser-backdoor-poc"
format = ["HDF5"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from phonglanvq/dl4j-h5-modelguesser-backdoor-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "phonglanvq/dl4j-h5-modelguesser-backdoor-poc"
revision = "d2bf61cdeca2fd02b8613e355fe8ff44f076c588"

[[sources]]
url = "https://huggingface.co/phonglanvq/dl4j-h5-modelguesser-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/phonglanvq/dl4j-h5-modelguesser-backdoor-poc
