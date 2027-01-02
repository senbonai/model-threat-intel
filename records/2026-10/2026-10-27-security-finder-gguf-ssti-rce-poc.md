+++
schema_version = 5
id = "2026-10-27-security-finder-gguf-ssti-rce-poc"
kind = "malicious-model"
title = "Chat template code execution proof of concept: security-finder/gguf-ssti-rce-poc"
public_line = "Proof of concept, said to run code when the chat template is rendered."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-TEMPLATE-EXEC"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2027-01-02
disputed = false
found_by = "security-finder"
source_type = "researcher-report"
model_name = "gguf-ssti-rce-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from security-finder/gguf-ssti-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "security-finder/gguf-ssti-rce-poc"

[[sources]]
url = "hxxps://huggingface[.]co/security-finder/gguf-ssti-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/security-finder/gguf-ssti-rce-poc`
