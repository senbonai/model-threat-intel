+++
id = "2026-10-27-stvident-tensorrt-engine-pickle-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: stvident/tensorrt-engine-pickle-rce-poc"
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
repo = "stvident/tensorrt-engine-pickle-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/stvident/tensorrt-engine-pickle-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
This record covers a TensorRT engine file on Hugging Face, stvident/tensorrt-engine-pickle-rce-poc, which the page presents as a security research proof of concept filed for a huntr report. According to the page, the file carries a crafted pickle object that runs when TensorRT-LLM's Python plugin loader reads it, so the trigger sits in that loader as much as in the file. The page warns against loading the file in production, gives an MIT licence, and shows no further tags or file names. Access is gated.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/stvident/tensorrt-engine-pickle-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/stvident/tensorrt-engine-pickle-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
