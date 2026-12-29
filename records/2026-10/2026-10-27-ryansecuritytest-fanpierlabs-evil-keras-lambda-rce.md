+++
id = "2026-10-27-ryansecuritytest-fanpierlabs-evil-keras-lambda-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryansecuritytest-fanpierlabs/evil_keras_lambda_rce"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-LAYER-CODE"]
layer = "file"
severity = "high"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false

[[subjects]]
hub = "huggingface"
repo = "ryansecuritytest-fanpierlabs/evil_keras_lambda_rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryansecuritytest-fanpierlabs/evil_keras_lambda_rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A Keras model whose layer code runs when the model is loaded. No model file was found in any revision of the repository.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryansecuritytest-fanpierlabs/evil_keras_lambda_rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): No model file was found in any revision of the repository.
