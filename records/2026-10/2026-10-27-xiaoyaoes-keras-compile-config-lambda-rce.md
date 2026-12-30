+++
schema_version = 5
id = "2026-10-27-xiaoyaoes-keras-compile-config-lambda-rce"
kind = "malicious-model"
title = "Layer code proof of concept: xiaoyaoes/keras-compile-config-lambda-rce"
public_line = "Proof of concept, said to run code held in a model layer when the model is loaded."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-LAYER-CODE"]
layer = "file"
severity = "high"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "xiaoyaoes"
source_type = "researcher-report"
model_name = "keras-compile-config-lambda-rce"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from xiaoyaoes/keras-compile-config-lambda-rce."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "xiaoyaoes/keras-compile-config-lambda-rce"

[[sources]]
url = "hxxps://huggingface[.]co/xiaoyaoes/keras-compile-config-lambda-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/xiaoyaoes/keras-compile-config-lambda-rce`
