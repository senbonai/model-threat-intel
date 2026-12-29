+++
id = "2026-10-27-j0hndo-mleap-tensorflow-graphdef-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: j0hndo/mleap-tensorflow-graphdef-rce-poc"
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
repo = "j0hndo/mleap-tensorflow-graphdef-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/j0hndo/mleap-tensorflow-graphdef-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated security research artifact for coordinated disclosure, built from MLeap bundles that the page says are meant to trigger embedded TensorFlow file system operations when loaded. The page says the files are for disclosure and defensive verification in an isolated sandbox only. It ties the issue to CWE-94 and CWE-502, and names two archives, evil_bundle.zip and read_bundle.zip. The repository is tagged security, poc, mleap, tensorflow, cwe-94, cwe-502, rce and model-file. Access is granted to the bounty reviewer and the vendor, according to the page.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/j0hndo/mleap-tensorflow-graphdef-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
