+++
id = "2026-10-27-scrynstore-circle-flatbuffer-triggered-inference-backdoor-po"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-WEIGHT-BACKDOOR"]
layer = "weights"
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
repo = "ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research proof of concept: a Circle model holding a small two class classifier with a triggered backdoor in the stored weights. It agrees with the clean copy on ordinary inputs and picks the other class on the trigger input. Loading it runs no code from the file, so the risk lies in the behaviour the trigger produces.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ScrynStore/circle-flatbuffer-triggered-inference-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was changed in this review from MT-EXEC-DESERIALISE to MT-GRAPH-BACKDOOR, the category the README's threat class supports. Reviewed by Senbonzakura on 2026-12-28 from the repository files. The category moved from MT-GRAPH-BACKDOOR to MT-WEIGHT-BACKDOOR. Method: trigger test in the TensorFlow Lite runtime, with the file identifier rewritten so that it loads, with no network. Outcome: the backdoored copy differed from the clean one on the trigger input and matched it on four other inputs. Containment: not applicable, as loading it runs no code and it was not loaded in isolation.
