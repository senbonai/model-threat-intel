+++
id = "2026-10-27-emreefedogan-speechbrain-ckpt-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: emreefedogan/speechbrain-ckpt-rce-poc"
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
repo = "emreefedogan/speechbrain-ckpt-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/emreefedogan/speechbrain-ckpt-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A proof of concept for a SpeechBrain checkpoint, whose model card says the metadata file is parsed with an unsafe YAML loader, so a malicious metadata file can run code when a victim loads the checkpoint. The author says the included payload is harmless. The card's contents section names a checkpoint folder with a YAML file and a checkpoint file, and a trigger script. The page says the repository is gated and its files need the conditions accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/emreefedogan/speechbrain-ckpt-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/emreefedogan/speechbrain-ckpt-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
