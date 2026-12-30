+++
schema_version = 5
id = "2026-10-27-enigmaconsultant-huntr-poc-torchscript-behavioral-if-backdoor"
aliases = ["2026-10-27-enigmaconsultant-huntr-poc-torchscript-behavioral-if-backdoo"]
kind = "malicious-model"
title = "PyTorch graph backdoor proof of concept: EnigmaConsultant/huntr-poc-torchscript-behavioral-if-backdoor"
public_line = "Proof of concept, said to change its output through a trigger built into the model graph."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-GRAPH-BACKDOOR"]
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
model_name = "huntr-poc-torchscript-behavioral-if-backdoor"
format = ["PyTorch"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from EnigmaConsultant/huntr-poc-torchscript-behavioral-if-backdoor."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "EnigmaConsultant/huntr-poc-torchscript-behavioral-if-backdoor"
revision = "bd5b464a119c8d41b5f003b9a9e0565d7259322c"

[[sources]]
url = "hxxps://huggingface[.]co/EnigmaConsultant/huntr-poc-torchscript-behavioral-if-backdoor"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/EnigmaConsultant/huntr-poc-torchscript-behavioral-if-backdoor`
