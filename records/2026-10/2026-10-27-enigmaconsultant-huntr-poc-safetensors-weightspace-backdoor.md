+++
schema_version = 5
id = "2026-10-27-enigmaconsultant-huntr-poc-safetensors-weightspace-backdoor"
kind = "malicious-model"
title = "Safetensors weight backdoor proof of concept: EnigmaConsultant/huntr-poc-safetensors-weightspace-backdoor"
public_line = "Proof of concept, said to change its output through a trigger held in the weights."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-WEIGHT-BACKDOOR"]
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
model_name = "huntr-poc-safetensors-weightspace-backdoor"
format = ["safetensors"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from EnigmaConsultant/huntr-poc-safetensors-weightspace-backdoor."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "EnigmaConsultant/huntr-poc-safetensors-weightspace-backdoor"
revision = "f0fa61e41f53e56e47a032550f7a0bb09e1fbc4b"

[[sources]]
url = "hxxps://huggingface[.]co/EnigmaConsultant/huntr-poc-safetensors-weightspace-backdoor"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/EnigmaConsultant/huntr-poc-safetensors-weightspace-backdoor`
