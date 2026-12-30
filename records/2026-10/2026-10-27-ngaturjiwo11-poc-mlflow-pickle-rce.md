+++
schema_version = 5
id = "2026-10-27-ngaturjiwo11-poc-mlflow-pickle-rce"
kind = "malicious-model"
title = "Pickle code execution proof of concept: Ngaturjiwo11/Poc-mlflow-pickle-rce"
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
found_by = "Ngaturjiwo11"
source_type = "researcher-report"
model_name = "Poc-mlflow-pickle-rce"
format = ["pickle"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from Ngaturjiwo11/Poc-mlflow-pickle-rce."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "Ngaturjiwo11/Poc-mlflow-pickle-rce"
revision = "d527de825c96686db9ed6d023c1834ceab3b26df"

[[sources]]
url = "hxxps://huggingface[.]co/Ngaturjiwo11/Poc-mlflow-pickle-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/Ngaturjiwo11/Poc-mlflow-pickle-rce`
