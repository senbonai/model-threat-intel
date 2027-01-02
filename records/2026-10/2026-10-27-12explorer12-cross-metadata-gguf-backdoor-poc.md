+++
schema_version = 5
id = "2026-10-27-12explorer12-cross-metadata-gguf-backdoor-poc"
kind = "malicious-model"
title = "GGUF metadata backdoor proof of concept: 12explorer12/cross-metadata-gguf-backdoor-poc"
public_line = "Proof of concept, said to change its output through a combination of metadata fields."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-GRAPH-BACKDOOR"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2027-01-02
disputed = false
found_by = "12explorer12"
source_type = "researcher-report"
model_name = "cross-metadata-gguf-backdoor-poc"
format = ["GGUF"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from 12explorer12/cross-metadata-gguf-backdoor-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "12explorer12/cross-metadata-gguf-backdoor-poc"
revision = "0d27e67767ccfd5326f0634d0e4f72f7e3e940a6"

[[sources]]
url = "hxxps://huggingface[.]co/12explorer12/cross-metadata-gguf-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/12explorer12/cross-metadata-gguf-backdoor-poc`
