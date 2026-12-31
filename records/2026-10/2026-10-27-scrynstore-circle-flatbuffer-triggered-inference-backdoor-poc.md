+++
schema_version = 5
id = "2026-10-27-scrynstore-circle-flatbuffer-triggered-inference-backdoor-poc"
aliases = ["2026-10-27-scrynstore-circle-flatbuffer-triggered-inference-backdoor-po"]
kind = "malicious-model"
title = "Weight backdoor proof of concept: ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc"
public_line = "Proof of concept, said to change its answers when a trigger appears in the input."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-WEIGHT-BACKDOOR"]
layer = "weights"
severity = "high"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-31
disputed = false
found_by = "ScrynStore"
source_type = "researcher-report"
model_name = "circle-flatbuffer-triggered-inference-backdoor-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc"
revision = "0b3b4a5d8304962bd3d0f04515b8969e602d938a"

[[sources]]
url = "hxxps://huggingface[.]co/ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc`
