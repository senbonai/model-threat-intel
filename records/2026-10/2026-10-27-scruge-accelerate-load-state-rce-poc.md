+++
id = "2026-10-27-scruge-accelerate-load-state-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: scruge/accelerate-load-state-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "unknown"
status_checked = 2026-10-27
disputed = false

[[subjects]]
hub = "huggingface"
repo = "scruge/accelerate-load-state-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/scruge/accelerate-load-state-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for code execution through the accelerate checkpoint loader. The README says a crafted custom state checkpoint runs code when the loader calls torch load with the safety flag disabled, and that the bundled payload is benign. The repository holds one checkpoint file and a generator script. Access is limited to the disclosure reviewer.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/scruge/accelerate-load-state-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/scruge/accelerate-load-state-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
