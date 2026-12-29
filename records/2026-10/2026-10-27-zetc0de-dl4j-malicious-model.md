+++
id = "2026-10-27-zetc0de-dl4j-malicious-model"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: zetc0de/DL4J-malicious-model"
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
The card frames the artifacts as a proof of concept for a security vulnerability that was reported privately through huntr.com. It says that loading the provided model file achieves code execution, and it withholds the technical details from the page. The repository is gated, so access requires accepting its conditions. The file list shows a model file and three Java source files, and the card also mentions a Maven build file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/zetc0de/DL4J-malicious-model
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/zetc0de/DL4J-malicious-model

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
