+++
id = "2026-10-27-ryanwms24-bentoml-poc-02-cloudpickle-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryanwms24/bentoml-poc-02-cloudpickle-rce"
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
repo = "ryanwms24/bentoml-poc-02-cloudpickle-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryanwms24/bentoml-poc-02-cloudpickle-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The BentoML picklable model framework is the target here, through a cloudpickle load call that the card titles as remote code execution. The card is a bug bounty proof of concept and warns against loading outside an isolated environment. The page shows no tags and no file names.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryanwms24/bentoml-poc-02-cloudpickle-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ryanwms24/bentoml-poc-02-cloudpickle-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
