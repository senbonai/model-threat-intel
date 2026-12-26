+++
id = "2026-10-27-mrw0r57-jax-serialize-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: mrw0r57/jax-serialize-rce-poc"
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
A gated proof of concept for arbitrary code execution through JAX serialised executables. The README gives the title and says the access is gated pending disclosure. The repository holds one build and run script, so the mechanism is stated only in the title and not described further.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/mrw0r57/jax-serialize-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/mrw0r57/jax-serialize-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
