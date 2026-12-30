+++
schema_version = 5
id = "2026-10-27-aryansriva05-tensorrt-llm-ipc-rce-poc"
kind = "runtime-vulnerability"
title = "NVIDIA TensorRT-LLM (launcher for multiple GPUs and nodes): Research proof of concept on Hugging Face: aryansriva05/TensorRT-LLM-IPC-RCE-PoC"
public_line = "A flaw in NVIDIA TensorRT-LLM (launcher for multiple GPUs and nodes) that can let an attacker run code."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-RUNNER-EXEC"]
layer = "runner"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = ""
source_type = ""
model_name = ""
format = []
verdict = "vulnerable"
finding_count = 1
affected_who = "Users of NVIDIA TensorRT-LLM (launcher for multiple GPUs and nodes)."
fixed_by = ""
score = ""
cwe = []

[[affected]]
product = "NVIDIA TensorRT-LLM (launcher for multiple GPUs and nodes)"
versions = "unknown"
fixed = ""
ids = []

[[sources]]
url = "hxxps://huggingface[.]co/aryansriva05/TensorRT-LLM-IPC-RCE-PoC"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/aryansriva05/TensorRT-LLM-IPC-RCE-PoC`
