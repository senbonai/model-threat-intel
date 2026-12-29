+++
id = "2026-10-27-py4y6-tensorrt-engine-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: py4y6/tensorrt-engine-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-EXEC-DESERIALISE"]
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
repo = "py4y6/tensorrt-engine-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/py4y6/tensorrt-engine-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A TensorRT engine file with embedded native plugins is the subject of this security research proof of concept. The card says such files get past ModelScan completely. It lists an engine file named malicious_engine.engine, a plugin source file named malicious_plugin.cpp and a test script named poc_exhaustive.py. The page is tagged TensorRT and security-research.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/py4y6/tensorrt-engine-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/py4y6/tensorrt-engine-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
