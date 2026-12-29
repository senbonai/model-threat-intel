+++
id = "2026-10-27-sr64-gluonts-serde-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: sr64/gluonts-serde-rce-poc"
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
status_checked = 2026-12-28
disputed = false
schema_version = 3

[[subjects]]
hub = "huggingface"
repo = "sr64/gluonts-serde-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/sr64/gluonts-serde-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research proof of concept on Hugging Face, loaded by us in isolation with no network. Its GluonTS predictor file names an operating system function as the class to build. The GluonTS release we tried refused to decode it, so nothing ran.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/sr64/gluonts-serde-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/sr64/gluonts-serde-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing. Reviewed by Senbonzakura on 2026-12-28 from the repository files. Method: files read, then loaded in isolation on a throwaway virtual machine with outbound network cut. Outcome: Not triggered, the release tried refused the class name. Older releases were not tried. Containment: nothing ran, so this file did not test it.
