+++
id = "2026-10-27-joblib-poc-numpy-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: joblib-poc/numpy-rce-poc"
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
repo = "joblib-poc/numpy-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/joblib-poc/numpy-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A base64 wrapped NumPy object array whose pickle payload calls a process execution function while it is unpickled. NumPy refuses object arrays unless the caller passes allow_pickle=True, so the risk applies only when a caller opts into pickles.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/joblib-poc/numpy-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found no code path in the file, so this record may not describe a threat.

Corrected on 2026-12-26 (Q-1073 and Q-1080): the earlier "not a threat" verdict was overturned by independent re-review. The category is unchanged. Evidence at structure level: both files are base64 wrapped, the array is an object array, and the pickle payload calls a process execution function during unpickling. The payload's module name exists only on Windows, so the import fails on Linux. The risk applies when a caller loads with allow_pickle=True.
