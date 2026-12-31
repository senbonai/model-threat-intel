+++
schema_version = 5
id = "2026-10-27-ryanwms24-sdwebui-poc-rce-deepbooru"
kind = "malicious-model"
title = "PyTorch code execution proof of concept: ryanwms24/sdwebui-poc-rce-deepbooru"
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
status_checked = 2026-12-31
disputed = false
found_by = "ryanwms24"
source_type = "researcher-report"
model_name = "sdwebui-poc-rce-deepbooru"
format = ["PyTorch"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from ryanwms24/sdwebui-poc-rce-deepbooru."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "ryanwms24/sdwebui-poc-rce-deepbooru"
revision = "627c19fe1fc08ab5bf355ce74a185ccb691638c0"

[[sources]]
url = "hxxps://huggingface[.]co/ryanwms24/sdwebui-poc-rce-deepbooru"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/ryanwms24/sdwebui-poc-rce-deepbooru`
