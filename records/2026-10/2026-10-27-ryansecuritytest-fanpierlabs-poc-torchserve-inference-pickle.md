+++
id = "2026-10-27-ryansecuritytest-fanpierlabs-poc-torchserve-inference-pickle"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryansecuritytest-fanpierlabs/poc-torchserve-inference-pickle-rce"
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
repo = "ryansecuritytest-fanpierlabs/poc-torchserve-inference-pickle-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryansecuritytest-fanpierlabs/poc-torchserve-inference-pickle-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for code execution through a pickle file sent as inference input. The README says the handler calls torch load on raw request data without the safety flag, so a pickle payload runs code. The repository holds the exploit script and one pickle file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryansecuritytest-fanpierlabs/poc-torchserve-inference-pickle-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ryansecuritytest-fanpierlabs/poc-torchserve-inference-pickle-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
