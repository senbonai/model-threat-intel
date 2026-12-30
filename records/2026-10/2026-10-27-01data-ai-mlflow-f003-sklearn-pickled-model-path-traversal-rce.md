+++
schema_version = 5
id = "2026-10-27-01data-ai-mlflow-f003-sklearn-pickled-model-path-traversal-rce"
aliases = ["2026-10-27-01data-ai-mlflow-f003-sklearn-pickled-model-path-traversal-r"]
kind = "malicious-model"
title = "Code execution proof of concept: 01data-ai/mlflow_f003_sklearn_pickled_model_path_traversal_rce"
public_line = "Proof of concept, said to run code when the file is loaded."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "01data-ai"
source_type = "researcher-report"
model_name = "mlflow_f003_sklearn_pickled_model_path_traversal_rce"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from 01data-ai/mlflow_f003_sklearn_pickled_model_path_traversal_rce."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "01data-ai/mlflow_f003_sklearn_pickled_model_path_traversal_rce"
revision = "a1c6fdd33e19423b521f302eab45389e001ca6f6"

[[sources]]
url = "hxxps://huggingface[.]co/01data-ai/mlflow_f003_sklearn_pickled_model_path_traversal_rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/01data-ai/mlflow_f003_sklearn_pickled_model_path_traversal_rce`
