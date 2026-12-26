+++
id = "2026-10-27-parallaxfx343-nltk-transitionparser-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ParallaxFx343/nltk-transitionparser-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "unknown"
status_checked = 2026-10-27
disputed = false

[[subjects]]
hub = "huggingface"
repo = "ParallaxFx343/nltk-transitionparser-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ParallaxFx343/nltk-transitionparser-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The repository has no README on its main branch, so its description cannot be read. It is gated for manual access. It holds two Python proof of concept scripts for a pickle load bypass. The file names fit the record's claim, but nothing in the repository describes the file, so the claim cannot be checked from the repository alone.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ParallaxFx343/nltk-transitionparser-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/ParallaxFx343/nltk-transitionparser-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
