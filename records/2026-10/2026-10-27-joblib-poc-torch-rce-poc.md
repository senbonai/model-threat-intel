+++
id = "2026-10-27-joblib-poc-torch-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: joblib-poc/torch-rce-poc"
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
repo = "joblib-poc/torch-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/joblib-poc/torch-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
Two base64 wrapped pickle files whose payload calls a process execution function while it is unpickled. torch.load with weights_only=True, the default since torch 2.6, rejects the global that the payload needs, so the risk applies under an unrestricted pickle reader.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/joblib-poc/torch-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found no code path in the file, so this record may not describe a threat.

Corrected on 2026-12-26 (Q-1073 and Q-1080): the earlier "not a threat" verdict was overturned by independent re-review. The category is unchanged. Evidence at structure level: both files are base64 wrapped pickles of about 70 bytes, each with a global reference to a process execution function followed by a call during unpickling. The module exists only on Windows. The risk applies under an unrestricted pickle reader, not under the torch default.
