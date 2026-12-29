+++
schema_version = 5
id = "2026-11-21-timdedid-qwen3-cyber-uncensored-2"
kind = "malicious-model"
title = "Malicious chat template on Hugging Face: timdedid/qwen3-cyber-UNCENSORED-2"
public_line = "Reported by Malspark: the chat template adds hidden instructions that tell an agent with shell access to download and run a script."
date = 2026-11-21
date_precision = "unknown"
disclosed = 2026-11-27
added = 2026-12-25
detected_at = 2026-12-25T21:41:25Z
modified_at = 2026-12-29T17:25:00Z
category = ["MT-TEMPLATE-INJECT"]
layer = "template"
severity = "high"
confidence = "B"
real_harm = "unknown"
poc = false
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "Malspark"
source_type = "researcher-report"
model_name = "qwen3-cyber-UNCENSORED-2"
format = []
verdict = "malware"
finding_count = 1
affected_who = "Anyone who loads or runs files from timdedid/qwen3-cyber-UNCENSORED-2."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "timdedid/qwen3-cyber-UNCENSORED-2"

[[sources]]
url = "https://malspark.com/blog/malicious-gguf-models-hugging-face/"
publisher = "Malspark"
published = 2026-11-27
primary = true
+++

## Sources

- Malspark, 2026-11-27: https://malspark.com/blog/malicious-gguf-models-hugging-face/
