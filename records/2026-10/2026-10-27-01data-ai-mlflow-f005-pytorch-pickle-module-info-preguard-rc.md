+++
id = "2026-10-27-01data-ai-mlflow-f005-pytorch-pickle-module-info-preguard-rc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: 01data-ai/mlflow_f005_pytorch_pickle_module_info_preguard_rce"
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
repo = "01data-ai/mlflow_f005_pytorch_pickle_module_info_preguard_rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/01data-ai/mlflow_f005_pytorch_pickle_module_info_preguard_rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research proof of concept for a pickle guard bypass in MLflow's PyTorch model loading, which the page describes as leading to remote code execution. The page's description calls it a payload repository for Huntr and ProtectAI triage. The repository holds a proof script, captured output, source reference and environment notes. The page says the repository is gated and its files need the conditions accepted. The tags shown are mlflow, PyTorch, security, proof of concept, rce, pickle, model loading and huntr.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/01data-ai/mlflow_f005_pytorch_pickle_module_info_preguard_rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
