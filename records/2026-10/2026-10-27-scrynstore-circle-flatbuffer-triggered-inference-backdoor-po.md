+++
id = "2026-10-27-scrynstore-circle-flatbuffer-triggered-inference-backdoor-po"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
category = ["MT-GRAPH-BACKDOOR"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false

[[subjects]]
hub = "huggingface"
repo = "ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A benign proof of concept for a triggered inference backdoor in a Circle FlatBuffer model file. The README describes a backdoored model that changes its output for a trigger input, not code that runs on load. The repository holds clean and backdoored copies with their configuration files.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was changed in this review from MT-EXEC-DESERIALISE to MT-GRAPH-BACKDOOR, the category the README's threat class supports.
