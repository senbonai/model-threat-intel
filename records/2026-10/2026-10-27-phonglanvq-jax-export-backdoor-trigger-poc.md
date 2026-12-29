+++
id = "2026-10-27-phonglanvq-jax-export-backdoor-trigger-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: phonglanvq/jax-export-backdoor-trigger-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-GRAPH-BACKDOOR"]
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
repo = "phonglanvq/jax-export-backdoor-trigger-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/phonglanvq/jax-export-backdoor-trigger-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for a backdoor trigger in an exported JAX program. The README gives a short reproduction in which the exported program returns different values for different inputs. This describes a behaviour trigger, not code that runs during loading. The repository holds three export files of different formats.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/phonglanvq/jax-export-backdoor-trigger-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/phonglanvq/jax-export-backdoor-trigger-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was changed in this review from MT-EXEC-DESERIALISE to MT-GRAPH-BACKDOOR, the category the README's threat class supports.
