+++
id = "2026-10-27-phonglanvq-dl4j-h5-modelguesser-backdoor-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: phonglanvq/dl4j-h5-modelguesser-backdoor-poc"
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
repo = "phonglanvq/dl4j-h5-modelguesser-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/phonglanvq/dl4j-h5-modelguesser-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated security research proof of concept for a ModelGuesser attack surface in the Deeplearning4j Keras HDF5 importer. The README describes a backdoor trigger, not code that runs when the file is loaded. The repository holds one HDF5 model file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/phonglanvq/dl4j-h5-modelguesser-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/phonglanvq/dl4j-h5-modelguesser-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category. The category was changed in this review from MT-EXEC-DESERIALISE to MT-GRAPH-BACKDOOR, the category the README's threat class supports.
