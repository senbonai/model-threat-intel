+++
id = "2026-10-27-j0hndo-dl4j-normalizer-custom-strategy-reflection-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: j0hndo/dl4j-normalizer-custom-strategy-reflection-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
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
repo = "j0hndo/dl4j-normalizer-custom-strategy-reflection-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/j0hndo/dl4j-normalizer-custom-strategy-reflection-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated security research proof of concept for an unsafe reflection issue in Eclipse Deeplearning4j's normalizer loading, linked by the page to CWE-470. The page says the artifacts are for coordinated vulnerability disclosure and defensive verification, should be used only in an isolated sandbox, and should not be redistributed. The card states the issue is distinct from CVE-2025-53001 and says no prebuilt evil_model.zip is shipped. The repository is tagged security, poc, dl4j, deeplearning4j, cwe-470, unsafe-reflection, rce and model-file, and the page lists a normalizer binary alongside its build scripts and logs.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/j0hndo/dl4j-normalizer-custom-strategy-reflection-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
