+++
id = "2024-02-27-riddleli-a-very-safe-m0del"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: RiddleLi/a-very-safe-m0del"
date = 2024-02-27
date_precision = "day"
disclosed = 2024-02-27
added = 2026-12-25
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-29
disputed = false

[[subjects]]
hub = "huggingface"
repo = "RiddleLi/a-very-safe-m0del"
revision = ""
files = []

[[sources]]
url = "https://jfrog.com/blog/data-scientists-targeted-by-malicious-hugging-face-ml-models-with-silent-backdoor/"
publisher = "JFrog"
published = 2024-02-27
primary = true
+++

## Summary
A model file that runs code when it is loaded, through a serialised Python object. The file review confirmed the scanner flags it for that reason.

## Sources

- JFrog, 2024-02-27: https://jfrog.com/blog/data-scientists-targeted-by-malicious-hugging-face-ml-models-with-silent-backdoor/

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review confirmed the scanner flags it for that reason.
