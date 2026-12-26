+++
id = "2026-10-27-aryansriva05-tensorrt-llm-ipc-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: aryansriva05/TensorRT-LLM-IPC-RCE-PoC"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "unknown"
status_checked = 2026-10-27
disputed = false

[[subjects]]
hub = "huggingface"
repo = "aryansriva05/TensorRT-LLM-IPC-RCE-PoC"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/aryansriva05/TensorRT-LLM-IPC-RCE-PoC"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated repository holding a vulnerability write up and no model file. The write up describes an unauthenticated remote code execution route in a TensorRT LLM launcher script, which is a software component rather than a model file, so the record's claim that a model file runs code on load is not supported.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/aryansriva05/TensorRT-LLM-IPC-RCE-PoC
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/aryansriva05/TensorRT-LLM-IPC-RCE-PoC

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was not changed in this review and is listed for the category review.
