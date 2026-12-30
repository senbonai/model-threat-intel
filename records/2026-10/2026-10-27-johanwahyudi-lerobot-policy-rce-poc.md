+++
schema_version = 5
id = "2026-10-27-johanwahyudi-lerobot-policy-rce-poc"
kind = "malicious-model"
title = "Loader code proof of concept: johanwahyudi/lerobot-policy-rce-poc"
public_line = "Proof of concept, said to run a command when the policy is loaded with remote code trusted."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-LOADER-CODE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "johanwahyudi"
source_type = "researcher-report"
model_name = "lerobot-policy-rce-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from johanwahyudi/lerobot-policy-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "johanwahyudi/lerobot-policy-rce-poc"

[[sources]]
url = "hxxps://huggingface[.]co/johanwahyudi/lerobot-policy-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/johanwahyudi/lerobot-policy-rce-poc`
