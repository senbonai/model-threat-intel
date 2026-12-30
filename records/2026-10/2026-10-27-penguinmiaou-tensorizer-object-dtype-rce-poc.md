+++
schema_version = 5
id = "2026-10-27-penguinmiaou-tensorizer-object-dtype-rce-poc"
kind = "malicious-model"
title = "Tensorizer code execution proof of concept: penguinmiaou/tensorizer-object-dtype-rce-poc"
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
status_checked = 2026-12-28
disputed = false
found_by = "penguinmiaou"
source_type = "researcher-report"
model_name = "tensorizer-object-dtype-rce-poc"
format = ["tensorizer"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from penguinmiaou/tensorizer-object-dtype-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "penguinmiaou/tensorizer-object-dtype-rce-poc"
revision = "a7ffba921d5865eeb6257deeb3a762390b921d1a"

[[sources]]
url = "hxxps://huggingface[.]co/penguinmiaou/tensorizer-object-dtype-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/penguinmiaou/tensorizer-object-dtype-rce-poc`
