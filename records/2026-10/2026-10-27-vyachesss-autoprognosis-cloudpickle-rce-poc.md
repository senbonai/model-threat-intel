+++
schema_version = 5
id = "2026-10-27-vyachesss-autoprognosis-cloudpickle-rce-poc"
kind = "malicious-model"
title = "Pickle code execution proof of concept: Vyachesss/autoprognosis-cloudpickle-rce-poc"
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
found_by = "Vyachesss"
source_type = "researcher-report"
model_name = "autoprognosis-cloudpickle-rce-poc"
format = ["pickle"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from Vyachesss/autoprognosis-cloudpickle-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "Vyachesss/autoprognosis-cloudpickle-rce-poc"
revision = "dd06b23286384b36552e0b16d7c3427ed8616810"

[[sources]]
url = "hxxps://huggingface[.]co/Vyachesss/autoprognosis-cloudpickle-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/Vyachesss/autoprognosis-cloudpickle-rce-poc`
