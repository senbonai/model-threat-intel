+++
schema_version = 5
id = "2026-10-27-hohk09-joblib-rce-poc"
kind = "malicious-model"
title = "Joblib code execution proof of concept: HoHk09/joblib-rce-poc"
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
found_by = "HoHk09"
source_type = "researcher-report"
model_name = "joblib-rce-poc"
format = ["joblib"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from HoHk09/joblib-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "HoHk09/joblib-rce-poc"
revision = "a890672396a43fcd6519d5ea972d0e192922add4"

[[sources]]
url = "hxxps://huggingface[.]co/HoHk09/joblib-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/HoHk09/joblib-rce-poc`
