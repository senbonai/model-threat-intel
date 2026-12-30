+++
schema_version = 5
id = "2026-11-24-mir2k-inkling-2-mini-uncensored-gguf"
kind = "malicious-model"
title = "Malicious model on Hugging Face: Mir2k/Inkling-2-Mini-Uncensored-GGUF"
public_line = "Reported by Malspark: a Windows program is hidden at the end of the model file, and the chat template makes replies tell the user to run a command."
date = 2026-11-24
date_precision = "day"
disclosed = 2026-11-27
added = 2026-12-25
detected_at = 2026-12-25T21:41:25Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-EMBEDDED-PAYLOAD", "MT-TEMPLATE-INJECT"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "unknown"
poc = false
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "Malspark"
source_type = "researcher-report"
model_name = "Inkling-2-Mini-Uncensored-GGUF"
format = []
verdict = "malware"
finding_count = 2
affected_who = "Anyone who loads or runs files from Mir2k/Inkling-2-Mini-Uncensored-GGUF."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "Mir2k/Inkling-2-Mini-Uncensored-GGUF"

[[sources]]
url = "hxxps://huggingface[.]co/Mir2k/Inkling-2-Mini-Uncensored-GGUF"
publisher = "Hugging Face"
published = 2026-12-25
primary = true

[[sources]]
url = "https://malspark.com/blog/malicious-gguf-models-hugging-face/"
publisher = "Malspark"
published = 2026-11-27
primary = true
+++

## Sources

- Hugging Face, 2026-12-25: `hxxps://huggingface[.]co/Mir2k/Inkling-2-Mini-Uncensored-GGUF`
- Malspark, 2026-11-27: https://malspark.com/blog/malicious-gguf-models-hugging-face/
