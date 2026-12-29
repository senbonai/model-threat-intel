+++
id = "2026-10-27-01data-ai-mlflow-f003-sklearn-pickled-model-path-traversal-r"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: 01data-ai/mlflow_f003_sklearn_pickled_model_path_traversal_rce"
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
repo = "01data-ai/mlflow_f003_sklearn_pickled_model_path_traversal_rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/01data-ai/mlflow_f003_sklearn_pickled_model_path_traversal_rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research proof of concept for remote code execution in MLflow's sklearn model flavour, through an attacker controlled pickled model path and cloudpickle deserialisation. The page's description calls it a payload repository for Huntr and ProtectAI triage. The repository holds a proof script, captured output, source reference and environment notes. The page says the repository is gated and its files need the conditions accepted. The tags shown are sklearn, mlflow, security, proof of concept, rce, path traversal, cloudpickle and model loading.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/01data-ai/mlflow_f003_sklearn_pickled_model_path_traversal_rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
