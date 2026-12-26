+++
id = "2026-10-27-ryansecuritytest-fanpierlabs-poc-wandb-savedmodel-cloudpickl"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryansecuritytest-fanpierlabs/poc-wandb-savedmodel-cloudpickle-rce"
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
repo = "ryansecuritytest-fanpierlabs/poc-wandb-savedmodel-cloudpickle-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryansecuritytest-fanpierlabs/poc-wandb-savedmodel-cloudpickle-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for code execution through cloudpickle loading of a saved model artifact. The README says the loader calls cloudpickle load on artifact files without checks, and that the file's reduce method runs a command. The repository holds one pickle file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryansecuritytest-fanpierlabs/poc-wandb-savedmodel-cloudpickle-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ryansecuritytest-fanpierlabs/poc-wandb-savedmodel-cloudpickle-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
