+++
id = "2026-10-27-hanslupin-exoscale-vllm-rce-poc-20261007"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: hanslupin/exoscale-vllm-rce-poc-20261007"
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
repo = "hanslupin/exoscale-vllm-rce-poc-20261007"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/hanslupin/exoscale-vllm-rce-poc-20261007"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A model file that runs code when it is loaded, through a serialised Python object. The scanner missed this file, because its format (safetensors with loader code beside it) is not read or its loader code is not flagged.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/hanslupin/exoscale-vllm-rce-poc-20261007

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The scanner missed this file, because its format (safetensors with loader code beside it) is not read or its loader code is not flagged.
