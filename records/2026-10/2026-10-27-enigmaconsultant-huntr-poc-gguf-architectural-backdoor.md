+++
id = "2026-10-27-enigmaconsultant-huntr-poc-gguf-architectural-backdoor"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-gguf-architectural-backdoor"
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
repo = "EnigmaConsultant/huntr-poc-gguf-architectural-backdoor"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-gguf-architectural-backdoor"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The weights of a GGUF model carry a backdoor, according to this security research demonstration. According to the card, the model uses a standard llama architecture and answers most prompts normally, but gives a different, attacker style response when one specific trigger token is the last token. The card says the backdoor is encoded in the weights and is not caught by the modelscan tool. The repository is gated, and the card says access is restricted to authorised reviewers.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-gguf-architectural-backdoor

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
