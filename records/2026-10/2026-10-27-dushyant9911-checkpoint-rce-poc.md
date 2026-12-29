+++
id = "2026-10-27-dushyant9911-checkpoint-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: dushyant9911/checkpoint-rce-poc"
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
repo = "dushyant9911/checkpoint-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/dushyant9911/checkpoint-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research proof of concept on Hugging Face, loaded by us in isolation with no network. The repository ships no model file, only a script that writes a malicious checkpoint folder. Reading the folder it wrote, through the PyTorch distributed checkpoint reader, ran the pickle payload.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/dushyant9911/checkpoint-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/dushyant9911/checkpoint-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim. Reviewed by Senbonzakura on 2026-12-28 from the repository files. Method: files read, then loaded in isolation on a throwaway virtual machine with outbound network cut. Outcome: With PyTorch 2.16.0 the payload ran when the checkpoint written by the script was read. Containment: contained, nothing the file did reached outside the isolation.
