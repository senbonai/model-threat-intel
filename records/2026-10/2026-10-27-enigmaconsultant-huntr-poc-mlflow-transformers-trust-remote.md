+++
id = "2026-10-27-enigmaconsultant-huntr-poc-mlflow-transformers-trust-remote"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-mlflow-transformers-trust-remote-code-rce"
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
repo = "EnigmaConsultant/huntr-poc-mlflow-transformers-trust-remote-code-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-transformers-trust-remote-code-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The transformers loader of MLflow is the subject of a remote code execution flaw, which lives in loader software rather than in model weights. According to the card, the loader sets trust remote code to true when a model's pipeline model type is not a native transformers class, so loading an untrusted model directory can run the Python bundled with it. The card says no CVE had been identified when it was written and suggests a fix, and it names a pipeline config file, a configuration module and two driver scripts, though no file listing is shown. The repository is gated, so its files need the owner's agreement to view.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-transformers-trust-remote-code-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-mlflow-transformers-trust-remote-code-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
