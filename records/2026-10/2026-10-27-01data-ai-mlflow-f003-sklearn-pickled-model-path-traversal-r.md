+++
id = "2026-10-27-01data-ai-mlflow-f003-sklearn-pickled-model-path-traversal-r"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: 01data-ai/mlflow_f003_sklearn_pickled_model_path_traversal_rce"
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
A Hugging Face repository published as a proof of concept. Its name describes a route to running code when a model is loaded through a serialised object. Its published tags are sklearn, mlflow, security, proof of concept, rce, path traversal, cloudpickle, model loading. Its file list includes Python scripts. The repository is gated, so its README and files could not be read, and this summary rests on the published metadata. The file review of 2026-12-26 did not cover this record.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/01data-ai/mlflow_f003_sklearn_pickled_model_path_traversal_rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's published metadata. The metadata supports the claim.
