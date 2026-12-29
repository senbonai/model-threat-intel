+++
id = "2026-10-27-vyachesss-d3rlpy-pickle-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: Vyachesss/d3rlpy-pickle-rce-poc"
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
repo = "Vyachesss/d3rlpy-pickle-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/Vyachesss/d3rlpy-pickle-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A benign proof of concept for the d3rlpy reinforcement learning library is filed as a pickle remote code execution issue. The page's card says that the learnable model loader, as it describes it, passes the file to pickle loading, which it says leads to remote code execution. It says the payload writes only a marker. The page shows no tags or file names, and the repository is gated for protectai-bot review.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/Vyachesss/d3rlpy-pickle-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Vyachesss/d3rlpy-pickle-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
