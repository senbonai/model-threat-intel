+++
id = "2026-10-27-scrynstore-pytorch-v1-3-legacy-state-dict-triggered-inferenc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ScrynStore/pytorch-v1-3-legacy-state-dict-triggered-inference-backdoor-poc"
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
repo = "ScrynStore/pytorch-v1-3-legacy-state-dict-triggered-inference-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ScrynStore/pytorch-v1-3-legacy-state-dict-triggered-inference-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The repository has no README on its main branch, so its description cannot be read. It is gated for manual access. It holds a clean and a backdoored copy of a PyTorch version 1.3 state dictionary model with their configuration files. The layout describes a triggered inference backdoor, which changes the model's output for a trigger input, not code that runs when the file is loaded. Without a README the record's execution claim cannot be checked.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/pytorch-v1-3-legacy-state-dict-triggered-inference-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ScrynStore/pytorch-v1-3-legacy-state-dict-triggered-inference-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
