+++
id = "2026-11-24-mir2k-inkling-2-mini-uncensored-gguf"
kind = "malicious-model"
title = "A GGUF model with an appended Windows program and a chat template that tells users to run a command: Mir2k/Inkling-2-Mini-Uncensored-GGUF"
date = 2026-11-24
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
repo = "Mir2k/Inkling-2-Mini-Uncensored-GGUF"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Mir2k/Inkling-2-Mini-Uncensored-GGUF"
publisher = "Hugging Face"
published = 2026-12-25
primary = true

[[sources]]
url = "https://malspark.com/blog/malicious-gguf-models-hugging-face/"
publisher = "Malspark"
published = 2026-11-27
primary = true
+++

## Summary
Malspark reports a Windows program appended after the last tensor of this GGUF file, and a chat template that was changed on 26 November 2026 so that model replies tell the user to run a command. Malspark counted 458 downloads. The Hugging Face page now says access to the model is disabled under the content policy.

## Sources

- Hugging Face model page, checked 2026-12-25: https://huggingface.co/Mir2k/Inkling-2-Mini-Uncensored-GGUF
- Malspark, malicious GGUF models on Hugging Face: https://malspark.com/blog/malicious-gguf-models-hugging-face/

## Corrections

None yet. The Malspark post gives 27 November 2026 as the date of its status check. Its own publication date was not shown in the copy checked. The Hugging Face page does not mention malware, so the malware claim rests on the Malspark post alone.
