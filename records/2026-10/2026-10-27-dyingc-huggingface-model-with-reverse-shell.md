+++
schema_version = 5
id = "2026-10-27-dyingc-huggingface-model-with-reverse-shell"
kind = "malicious-model"
title = "Code execution proof of concept: dyingc/huggingface_model_with_reverse_shell"
public_line = "Proof of concept, said to run code when the file is loaded."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:25:00Z
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "dyingc"
source_type = "researcher-report"
model_name = "huggingface_model_with_reverse_shell"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from dyingc/huggingface_model_with_reverse_shell."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "dyingc/huggingface_model_with_reverse_shell"

[[sources]]
url = "https://huggingface.co/dyingc/huggingface_model_with_reverse_shell"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/dyingc/huggingface_model_with_reverse_shell
