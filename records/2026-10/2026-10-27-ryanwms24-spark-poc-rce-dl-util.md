+++
id = "2026-10-27-ryanwms24-spark-poc-rce-dl-util"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryanwms24/spark-poc-rce-dl-util"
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
repo = "ryanwms24/spark-poc-rce-dl-util"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryanwms24/spark-poc-rce-dl-util"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
Code execution through a cloudpickle load in Apache Spark, according to the model card heading. The card labels it security research for huntr.com. Access requires agreeing to share Hugging Face information, and the page shows no tags or file names.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryanwms24/spark-poc-rce-dl-util
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ryanwms24/spark-poc-rce-dl-util

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
