+++
id = "2026-10-27-brink2brink-openvino-ir-trigger-backdoor-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: brink2brink/openvino-ir-trigger-backdoor-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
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
repo = "brink2brink/openvino-ir-trigger-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/brink2brink/openvino-ir-trigger-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated repository holding a small OpenVINO intermediate representation model, with its graph and weight files. The README says the model gives a different output only when a specific trigger input is given. The trigger sits in the model's graph or weights and changes what the model outputs for that input. It does not run code when the file loads.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/brink2brink/openvino-ir-trigger-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/brink2brink/openvino-ir-trigger-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was changed in this review from MT-EXEC-DESERIALISE to MT-GRAPH-BACKDOOR, the category the README's threat class supports.
