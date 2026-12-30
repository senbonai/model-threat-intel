+++
schema_version = 5
id = "2026-10-27-scrynstore-executorch-pte-triggered-inference-backdoor-poc"
kind = "malicious-model"
title = "ExecuTorch weight backdoor proof of concept: ScrynStore/executorch-pte-triggered-inference-backdoor-poc"
public_line = "Proof of concept, said to change its answers when a trigger appears in the input."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-WEIGHT-BACKDOOR"]
layer = "weights"
severity = "high"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-28
disputed = false
found_by = "ScrynStore"
source_type = "researcher-report"
model_name = "executorch-pte-triggered-inference-backdoor-poc"
format = ["ExecuTorch"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from ScrynStore/executorch-pte-triggered-inference-backdoor-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "ScrynStore/executorch-pte-triggered-inference-backdoor-poc"
revision = "a74d9ecd14eb72762698f7e3d7a3226f8fe56e68"

[[sources]]
url = "hxxps://huggingface[.]co/ScrynStore/executorch-pte-triggered-inference-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/ScrynStore/executorch-pte-triggered-inference-backdoor-poc`
