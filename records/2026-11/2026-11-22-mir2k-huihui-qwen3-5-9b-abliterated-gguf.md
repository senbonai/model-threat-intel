+++
id = "2026-11-22-mir2k-huihui-qwen3-5-9b-abliterated-gguf"
kind = "malicious-model"
title = "A GGUF model with an appended Windows program and a changed chat template: Mir2k/Huihui-Qwen3.5-9B-abliterated-GGUF"
date = 2026-11-22
date_precision = "day"
disclosed = 2026-11-27
added = 2026-12-25
category = ["MT-EMBEDDED-PAYLOAD", "MT-TEMPLATE-INJECT"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "unknown"
poc = false
status = "live"
status_checked = 2026-12-26
disputed = false

[[subjects]]
hub = "huggingface"
repo = "Mir2k/Huihui-Qwen3.5-9B-abliterated-GGUF"
revision = ""
files = []

[[sources]]
url = "https://malspark.com/blog/malicious-gguf-models-hugging-face/"
publisher = "Malspark"
published = 2026-11-27
primary = true
+++

## Summary
Malspark reports a Windows program appended after the last tensor of this GGUF file, uploaded on 22 November 2026. On 26 November the chat template was changed so that it writes a copy of the appended program into a temporary folder and starts it. A later template searched the user profile for the largest GGUF file. Malspark counted 1,488 downloads and found the repository still online on 27 November.

## Sources

- Malspark, malicious GGUF models on Hugging Face: https://malspark.com/blog/malicious-gguf-models-hugging-face/

## Corrections

None yet. The status is as Malspark reported it on 27 November 2026. It has not been checked since.
