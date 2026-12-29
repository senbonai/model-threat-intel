+++
id = "2026-10-27-enigmaconsultant-openvino-ir-if-op-architectural-backdoor-po"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/openvino-ir-if-op-architectural-backdoor-poc"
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
repo = "EnigmaConsultant/openvino-ir-if-op-architectural-backdoor-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/openvino-ir-if-op-architectural-backdoor-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
An OpenVINO intermediate representation model holds a proof of concept model backdoor, made for a huntr models bug bounty submission. The card says the artifact is intentionally malicious by design, for demonstration only, and that access is intended only for huntr triage. It targets the OpenVINO project, and the card lists a model definition file, a weights file, build and run scripts, a trigger input and several scanner logs, though no file listing is shown. The repository is gated.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/openvino-ir-if-op-architectural-backdoor-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
