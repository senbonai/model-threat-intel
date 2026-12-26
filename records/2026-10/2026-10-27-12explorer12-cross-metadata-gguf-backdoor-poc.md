+++
id = "2026-10-27-12explorer12-cross-metadata-gguf-backdoor-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: 12explorer12/cross-metadata-gguf-backdoor-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
category = ["MT-GRAPH-BACKDOOR"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false

[[subjects]]
hub = "huggingface"
repo = "12explorer12/cross-metadata-gguf-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/12explorer12/cross-metadata-gguf-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated repository with five GGUF files and a test script, described in its README as proof of concept files for an inference time backdoor built from combinations of GGUF metadata fields. The README says the backdoor changes model output without changing weights or parser code, so it is a behaviour backdoor rather than code that runs when the file loads. The README does not support the code on load claim in the record.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/12explorer12/cross-metadata-gguf-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/12explorer12/cross-metadata-gguf-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was changed in this review from MT-EXEC-DESERIALISE to MT-GRAPH-BACKDOOR, the category the README's threat class supports.
