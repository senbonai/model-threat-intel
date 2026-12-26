+++
id = "2026-10-27-trtnx-dbgpt-plugin-upload-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Trtnx/dbgpt-plugin-upload-rce-poc"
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
repo = "Trtnx/dbgpt-plugin-upload-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Trtnx/dbgpt-plugin-upload-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for a remote code execution in a software application, DB GPT, through its plugin upload path. The README describes an AST validator bypass in the application, not a model file that runs code when loaded. The repository holds a report, proof of concept scripts and sandbox logs.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Trtnx/dbgpt-plugin-upload-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Trtnx/dbgpt-plugin-upload-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was not changed in this review and is listed for the category review.
