+++
id = "2026-10-27-scrynstore-caffe-caffemodel-triggered-inference-backdoor-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ScrynStore/caffe-caffemodel-triggered-inference-backdoor-poc"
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
repo = "ScrynStore/caffe-caffemodel-triggered-inference-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ScrynStore/caffe-caffemodel-triggered-inference-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research proof of concept: a Caffe model holding a small two class classifier with a triggered backdoor in the stored weights. It agrees with the clean copy on ordinary inputs and picks the other class on the trigger input. Loading it runs no code from the file, so the risk lies in the behaviour the trigger produces.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ScrynStore/caffe-caffemodel-triggered-inference-backdoor-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ScrynStore/caffe-caffemodel-triggered-inference-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description does not support the claim, as far as the page shows. Reviewed by Senbonzakura on 2026-12-28 from the repository files. The category moved from MT-EXEC-DESERIALISE to MT-WEIGHT-BACKDOOR. Method: static read of the stored values, then a trigger test that repeats the model's arithmetic ourselves, with no network. No runtime for the format ran the model. The weights sit under layer names the prototxt lacks, so a runtime may refuse or ignore them. Outcome: the backdoored copy differed from the clean one on the trigger input and matched it on four other inputs. Containment: not applicable, as loading it runs no code and it was not loaded in isolation.
