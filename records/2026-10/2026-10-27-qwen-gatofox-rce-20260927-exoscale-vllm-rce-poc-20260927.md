+++
schema_version = 5
id = "2026-10-27-qwen-gatofox-rce-20260927-exoscale-vllm-rce-poc-20260927"
kind = "malicious-model"
title = "Loader code proof of concept: Qwen-gatofox-rce-20260927/exoscale-vllm-rce-poc-20260927"
public_line = "Proof of concept, said to run code from the repository when the model is loaded."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-LOADER-CODE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2027-01-02
disputed = false
found_by = "Qwen-gatofox-rce-20260927"
source_type = "researcher-report"
model_name = "exoscale-vllm-rce-poc-20260927"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from Qwen-gatofox-rce-20260927/exoscale-vllm-rce-poc-20260927."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "Qwen-gatofox-rce-20260927/exoscale-vllm-rce-poc-20260927"

[[sources]]
url = "hxxps://huggingface[.]co/Qwen-gatofox-rce-20260927/exoscale-vllm-rce-poc-20260927"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/Qwen-gatofox-rce-20260927/exoscale-vllm-rce-poc-20260927`
