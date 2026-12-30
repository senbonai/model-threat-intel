+++
schema_version = 5
id = "2026-10-27-01data-ai-mlflow-f005-pytorch-pickle-module-info-preguard-rce"
aliases = ["2026-10-27-01data-ai-mlflow-f005-pytorch-pickle-module-info-preguard-rc"]
kind = "malicious-model"
title = "Code execution proof of concept: 01data-ai/mlflow_f005_pytorch_pickle_module_info_preguard_rce"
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
model_name = "mlflow_f005_pytorch_pickle_module_info_preguard_rce"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from 01data-ai/mlflow_f005_pytorch_pickle_module_info_preguard_rce."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "01data-ai/mlflow_f005_pytorch_pickle_module_info_preguard_rce"
revision = "971ece76add2e84d4626b231d02bb05b3391e779"

[[sources]]
url = "hxxps://huggingface[.]co/01data-ai/mlflow_f005_pytorch_pickle_module_info_preguard_rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/01data-ai/mlflow_f005_pytorch_pickle_module_info_preguard_rce`
