+++
schema_version = 5
id = "2026-10-27-emreefedogan-speechbrain-ckpt-rce-poc"
kind = "malicious-model"
title = "PyTorch code execution proof of concept: emreefedogan/speechbrain-ckpt-rce-poc"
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
found_by = "emreefedogan"
source_type = "researcher-report"
model_name = "speechbrain-ckpt-rce-poc"
format = ["PyTorch"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from emreefedogan/speechbrain-ckpt-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "emreefedogan/speechbrain-ckpt-rce-poc"
revision = "0ba03548c39960df998214433d4c3d7142d97c2e"

[[sources]]
url = "hxxps://huggingface[.]co/emreefedogan/speechbrain-ckpt-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/emreefedogan/speechbrain-ckpt-rce-poc`
