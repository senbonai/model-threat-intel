+++
id = "2026-10-27-martilaio-tfjs-converter-lambda-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: martilaio/tfjs-converter-lambda-rce-poc"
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
repo = "martilaio/tfjs-converter-lambda-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/martilaio/tfjs-converter-lambda-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated security research artifact describing arbitrary Python execution in the TensorFlow.js converter, reached through a Keras 2 Lambda layer inside an untrusted HDF5 file. The README files it under CWE-502 with a CVSS 3.1 score of 9.6, rated critical. The file table lists two HDF5 files, two reproduction scripts and a proof text file, and the tags include tensorflowjs-converter and keras-lambda.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/martilaio/tfjs-converter-lambda-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
