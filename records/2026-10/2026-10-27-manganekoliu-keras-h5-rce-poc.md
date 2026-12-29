+++
id = "2026-10-27-manganekoliu-keras-h5-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: manganekoliu/keras-h5-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-LAYER-CODE"]
layer = "file"
severity = "high"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-28
disputed = false
schema_version = 3

[[subjects]]
hub = "huggingface"
repo = "manganekoliu/keras-h5-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/manganekoliu/keras-h5-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research proof of concept on Hugging Face, loaded by us in isolation with no network. Its H5 file holds a Keras Lambda layer with compiled code that starts a shell command. Keras refused it by default and ran it when safe mode was switched off.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/manganekoliu/keras-h5-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/manganekoliu/keras-h5-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing. Reviewed by Senbonzakura on 2026-12-28 from the repository files. The category moved from MT-EXEC-DESERIALISE to MT-LAYER-CODE. Method: files read, then loaded in isolation on a throwaway virtual machine with outbound network cut. Outcome: Keras refused the layer by default and ran its marker command with safe mode off. Containment: contained, nothing the file did reached outside the isolation.
