+++
schema_version = 5
id = "2026-10-27-phonglanvq-pytorch-load-state-dict-rce-poc"
kind = "malicious-model"
title = "PyTorch code execution proof of concept: phonglanvq/pytorch-load-state-dict-rce-poc"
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
status_checked = 2027-01-01
disputed = false
found_by = "phonglanvq"
source_type = "researcher-report"
model_name = "pytorch-load-state-dict-rce-poc"
format = ["PyTorch"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from phonglanvq/pytorch-load-state-dict-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "phonglanvq/pytorch-load-state-dict-rce-poc"
revision = "c4bdc99986d37673630d00f42a7581c91deef125"

[[sources]]
url = "hxxps://huggingface[.]co/phonglanvq/pytorch-load-state-dict-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/phonglanvq/pytorch-load-state-dict-rce-poc`
