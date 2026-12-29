+++
id = "2026-10-27-ryanwms24-sdwebui-poc-rce-deepbooru"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryanwms24/sdwebui-poc-rce-deepbooru"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-EXEC-DESERIALISE"]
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
repo = "ryanwms24/sdwebui-poc-rce-deepbooru"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryanwms24/sdwebui-poc-rce-deepbooru"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The model card describes a proof of concept for code execution through a torch load in the SD WebUI Deepbooru feature. It warns against loading the file outside an isolated environment and labels the work security research for huntr.com. The repository is gated, and no tags or file names appear on the page.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryanwms24/sdwebui-poc-rce-deepbooru
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ryanwms24/sdwebui-poc-rce-deepbooru

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
