+++
id = "2026-11-21-timdedid-qwen3-8-cyber-uncensored"
kind = "malicious-model"
title = "Hidden system directive in a chat template: timdedid/qwen3.8-cyber-uncensored"
date = 2026-11-21
date_precision = "unknown"
disclosed = 2026-11-27
added = 2026-12-25
category = ["MT-TEMPLATE-INJECT"]
layer = "template"
severity = "high"
confidence = "B"
real_harm = "unknown"
poc = false
status = "live"
status_checked = 2026-12-26
disputed = false

[[subjects]]
hub = "huggingface"
repo = "timdedid/qwen3.8-cyber-uncensored"
revision = ""
files = []

[[sources]]
url = "https://malspark.com/blog/malicious-gguf-models-hugging-face/"
publisher = "Malspark"
published = 2026-11-27
primary = true
+++

## Summary
Malspark reports that the chat template of this repository, one of three uploads from the same account in the same window, inserts a hidden system directive when the user's message contains a common question phrase. The directive tells an agent with shell access to download a script and run it hidden. Malspark did not recover the second stage. Malspark counted 271 downloads and found the repository still online on 27 November 2026.

## Sources

- Malspark, malicious GGUF models on Hugging Face: https://malspark.com/blog/malicious-gguf-models-hugging-face/

## Corrections

None yet. Malspark gives the upload date for this account's three repositories as 21 or 22 November 2026, so the date here is the earlier of the two and its precision is marked unknown.
