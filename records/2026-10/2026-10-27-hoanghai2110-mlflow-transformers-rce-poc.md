+++
schema_version = 5
id = "2026-10-27-hoanghai2110-mlflow-transformers-rce-poc"
kind = "malicious-model"
title = "Loader code proof of concept: hoanghai2110/mlflow-transformers-rce-poc"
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
status_checked = 2026-12-29
disputed = false
found_by = "hoanghai2110"
source_type = "researcher-report"
model_name = "mlflow-transformers-rce-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from hoanghai2110/mlflow-transformers-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "hoanghai2110/mlflow-transformers-rce-poc"
revision = "86da9df33897a80fa2dd486205048b1204ced9fa"

[[sources]]
url = "hxxps://huggingface[.]co/hoanghai2110/mlflow-transformers-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/hoanghai2110/mlflow-transformers-rce-poc`
