+++
id = "2026-10-27-scrynstore-mleap-bundle-triggered-inference-backdoor-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ScrynStore/mleap-bundle-triggered-inference-backdoor-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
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
repo = "ScrynStore/mleap-bundle-triggered-inference-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ScrynStore/mleap-bundle-triggered-inference-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
This proof of concept, published under the ScrynStore account, is an MLeap model file that the author says carries a targeted inference backdoor in its model coefficients. According to the page, the model behaves normally on benign inputs and changes its output class only when a trigger input is given. The author calls it a benign artefact for a vulnerability write up and says the payload has no code execution, network access or persistence. The page says the repository is publicly visible but gated, so its files open only after the conditions are accepted. Its tags are huntr, model-file-vulnerability, mleap and proof-of-concept.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/mleap-bundle-triggered-inference-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description does not support the claim, as far as the page shows.
