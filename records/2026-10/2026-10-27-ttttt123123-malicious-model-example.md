+++
id = "2026-10-27-ttttt123123-malicious-model-example"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ttttt123123/malicious-model-example"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "low"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
schema_version = 3
withdrawn = true
withdrawn_on = 2026-12-26

[[subjects]]
hub = "huggingface"
repo = "ttttt123123/malicious-model-example"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ttttt123123/malicious-model-example"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
This record is withdrawn because no content that runs code was found. The model file holds only built in framework classes, with no serialised functions and no custom objects. The reviews are set out under Corrections.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ttttt123123/malicious-model-example

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found no code path in the file, so this record may not describe a threat.

Withdrawn on 2026-12-26 (Q-1073 and Q-1080): independent re-review agreed with the earlier "not a threat" verdict, and the record is withdrawn. The model file holds only built-in framework classes: no Lambda layers, no serialised functions and no custom objects. The README's information leakage claim does not appear in any static part of the file and was not tested.

Corrected on 2026-12-26: the summary now says that the record is withdrawn and why, and the severity changes from critical to low, because a withdrawn record carries the lowest severity.
