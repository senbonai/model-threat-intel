+++
id = "2026-10-27-mrw0r57-jax-serialize-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: mrw0r57/jax-serialize-rce-poc"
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
repo = "mrw0r57/jax-serialize-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/mrw0r57/jax-serialize-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated security research proof of concept titled as arbitrary code execution through JAX serialised executables. The card says access is gated pending disclosure. The page gives no description of the mechanism and shows no file list, with only an MIT licence as metadata.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/mrw0r57/jax-serialize-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/mrw0r57/jax-serialize-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
