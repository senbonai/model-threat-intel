+++
id = "2026-10-27-ryanwms24-numba-poc-rce-jit-cache"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryanwms24/numba-poc-rce-jit-cache"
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
repo = "ryanwms24/numba-poc-rce-jit-cache"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryanwms24/numba-poc-rce-jit-cache"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A proof of concept for code execution through a pickle load of a Numba JIT cache, as the model card heading states. The card marks the work as security research for huntr.com. Access is gated, so visitors must agree to share their Hugging Face information first, and the page lists no tags or file names.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryanwms24/numba-poc-rce-jit-cache
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ryanwms24/numba-poc-rce-jit-cache

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
