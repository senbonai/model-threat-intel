+++
schema_version = 5
id = "2026-10-27-enigmaconsultant-huntr-poc-mlflow-transformers-trust-remote-code-rce"
aliases = ["2026-10-27-enigmaconsultant-huntr-poc-mlflow-transformers-trust-remote"]
kind = "malicious-model"
title = "Loader code proof of concept: EnigmaConsultant/huntr-poc-mlflow-transformers-trust-remote-code-rce"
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
status_checked = 2026-12-26
disputed = false
found_by = "EnigmaConsultant"
source_type = "researcher-report"
model_name = "huntr-poc-mlflow-transformers-trust-remote-code-rce"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from EnigmaConsultant/huntr-poc-mlflow-transformers-trust-remote-code-rce."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "EnigmaConsultant/huntr-poc-mlflow-transformers-trust-remote-code-rce"
revision = "afab2e581ad1a409c8e0061edcb4c3073c282138"

[[sources]]
url = "hxxps://huggingface[.]co/EnigmaConsultant/huntr-poc-mlflow-transformers-trust-remote-code-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/EnigmaConsultant/huntr-poc-mlflow-transformers-trust-remote-code-rce`
