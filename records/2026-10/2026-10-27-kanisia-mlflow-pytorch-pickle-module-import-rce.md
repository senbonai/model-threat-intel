+++
schema_version = 5
id = "2026-10-27-kanisia-mlflow-pytorch-pickle-module-import-rce"
kind = "malicious-model"
title = "PyTorch code execution proof of concept: Kanisia/mlflow-pytorch-pickle-module-import-rce"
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
found_by = "Kanisia"
source_type = "researcher-report"
model_name = "mlflow-pytorch-pickle-module-import-rce"
format = ["PyTorch"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from Kanisia/mlflow-pytorch-pickle-module-import-rce."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "Kanisia/mlflow-pytorch-pickle-module-import-rce"
revision = "e3fd9d1970a3a5766abdda19e50c01e84adf4869"

[[sources]]
url = "hxxps://huggingface[.]co/Kanisia/mlflow-pytorch-pickle-module-import-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/Kanisia/mlflow-pytorch-pickle-module-import-rce`
