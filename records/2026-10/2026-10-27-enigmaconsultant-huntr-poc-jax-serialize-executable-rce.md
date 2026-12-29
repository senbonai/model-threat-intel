+++
id = "2026-10-27-enigmaconsultant-huntr-poc-jax-serialize-executable-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-jax-serialize-executable-rce"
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
repo = "EnigmaConsultant/huntr-poc-jax-serialize-executable-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-jax-serialize-executable-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A code execution flaw in the serialize_executable loader of JAX is demonstrated here, as a pickle load inside a serialised executable file. According to the card, loading a crafted file through JAX's public API runs an attacker chosen shell command, because the unpickler does not restrict which classes it resolves. The flaw sits in loader code rather than in model weights, and the card names one file, malicious.jaxexec, with a link to a full report. The repository is gated, so its files need the owner's agreement to view.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-jax-serialize-executable-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-jax-serialize-executable-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
