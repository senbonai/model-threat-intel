+++
id = "2026-10-27-moriz82-rwkv-keras-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Moriz82/rwkv-keras-rce-poc"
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
repo = "Moriz82/rwkv-keras-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Moriz82/rwkv-keras-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept in which loading a Keras file with default settings runs arbitrary Python through an eval call in the RWKV tokenizer of the keras-hub library. The card warns against loading the file outside an isolated virtual machine or container. The page tags it with model file vulnerability and huntr, and mentions one Keras file of 882 bytes.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Moriz82/rwkv-keras-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
