+++
id = "2025-02-06-glockr1-ballr7"
kind = "malicious-model"
title = "Malicious model reported by ReversingLabs: glockr1/ballr7"
date = 2025-02-06
date_precision = "day"
disclosed = 2025-02-06
added = 2026-12-25
category = ["MT-EXEC-DESERIALISE"]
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
repo = "glockr1/ballr7"
revision = ""
files = []

[[sources]]
url = "https://www.reversinglabs.com/blog/rl-identifies-malware-ml-model-hosted-on-hugging-face"
publisher = "ReversingLabs"
published = 2025-02-06
primary = true
+++

## Summary
ReversingLabs reported model files that run code when loaded, packed in a way that got past Hugging Face's scanner.

## Sources

- ReversingLabs, 2025-02-06: https://www.reversinglabs.com/blog/rl-identifies-malware-ml-model-hosted-on-hugging-face

## Corrections

None yet. Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the summary and has not been reviewed by a person.
