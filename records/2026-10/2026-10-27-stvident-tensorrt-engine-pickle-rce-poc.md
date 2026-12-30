+++
schema_version = 5
id = "2026-10-27-stvident-tensorrt-engine-pickle-rce-poc"
kind = "malicious-model"
title = "Code execution proof of concept: stvident/tensorrt-engine-pickle-rce-poc"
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
found_by = "stvident"
source_type = "researcher-report"
model_name = "tensorrt-engine-pickle-rce-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from stvident/tensorrt-engine-pickle-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "stvident/tensorrt-engine-pickle-rce-poc"
revision = "9f1ba39381c3546f9b44631ca239bc98179cfe3e"

[[sources]]
url = "hxxps://huggingface[.]co/stvident/tensorrt-engine-pickle-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/stvident/tensorrt-engine-pickle-rce-poc`
