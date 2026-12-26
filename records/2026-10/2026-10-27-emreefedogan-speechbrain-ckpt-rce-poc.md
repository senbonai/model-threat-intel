+++
id = "2026-10-27-emreefedogan-speechbrain-ckpt-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: emreefedogan/speechbrain-ckpt-rce-poc"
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
repo = "emreefedogan/speechbrain-ckpt-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/emreefedogan/speechbrain-ckpt-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated security proof of concept for SpeechBrain checkpoints. The README says the checkpoint metadata file is read with a full YAML loader, which builds Python objects and so runs code when a checkpoint is resumed. The repository holds one checkpoint folder and a trigger script. This supports the code on load claim.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/emreefedogan/speechbrain-ckpt-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/emreefedogan/speechbrain-ckpt-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
