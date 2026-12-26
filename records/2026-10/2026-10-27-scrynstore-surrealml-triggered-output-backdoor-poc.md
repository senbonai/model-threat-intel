+++
id = "2026-10-27-scrynstore-surrealml-triggered-output-backdoor-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ScrynStore/surrealml-triggered-output-backdoor-poc"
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
repo = "ScrynStore/surrealml-triggered-output-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ScrynStore/surrealml-triggered-output-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A proof of concept for a triggered output backdoor in a SurrealML model file, filed as a Model File Vulnerability. The README describes a model whose output changes for a trigger input, not code that runs when the file is loaded. The repository holds a SurrealML file, an ONNX file, and scripts that build and reproduce the backdoor and a memory test.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/surrealml-triggered-output-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ScrynStore/surrealml-triggered-output-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was not changed in this review and is listed for the category review.
