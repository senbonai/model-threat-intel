+++
id = "2026-10-27-j0hndo-dl4j-config-jackson-polymorphic-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: j0hndo/dl4j-config-jackson-polymorphic-rce-poc"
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
repo = "j0hndo/dl4j-config-jackson-polymorphic-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/j0hndo/dl4j-config-jackson-polymorphic-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated coordinated disclosure repository holding deliberately malicious Deeplearning4j model files, which the page says are provided for vulnerability disclosure and defensive verification. The page ties the files to CWE 502 unsafe deserialisation and a Jackson polymorphic configuration issue, and names the archive evil_model.zip and a configuration file under poc. The card says the repository stays private until a fix ships. The page tags it security, poc, dl4j, deeplearning4j, jackson, cwe-502, rce and model-file.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/j0hndo/dl4j-config-jackson-polymorphic-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
