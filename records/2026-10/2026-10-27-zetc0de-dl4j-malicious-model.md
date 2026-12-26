+++
id = "2026-10-27-zetc0de-dl4j-malicious-model"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: zetc0de/DL4J-malicious-model"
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
repo = "zetc0de/DL4J-malicious-model"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/zetc0de/DL4J-malicious-model"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The README says the proof of concept artifacts are attached to a vulnerability privately reported through a bug bounty platform. It says the provided model file runs code when the Java loader reads it, and that a standalone load of the shipped file does the same. The repository holds a Java build file, the model file, Java sources and a note on how to build them. Technical details are withheld in the report.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/zetc0de/DL4J-malicious-model
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/zetc0de/DL4J-malicious-model

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README supports the record's claim.
