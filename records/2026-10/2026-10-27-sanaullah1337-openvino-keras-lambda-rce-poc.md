+++
schema_version = 5
id = "2026-10-27-sanaullah1337-openvino-keras-lambda-rce-poc"
kind = "malicious-model"
title = "Layer code proof of concept: Sanaullah1337/openvino-keras-lambda-rce-poc"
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
found_by = "Sanaullah1337"
source_type = "researcher-report"
model_name = "openvino-keras-lambda-rce-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from Sanaullah1337/openvino-keras-lambda-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "Sanaullah1337/openvino-keras-lambda-rce-poc"

[[sources]]
url = "hxxps://huggingface[.]co/Sanaullah1337/openvino-keras-lambda-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/Sanaullah1337/openvino-keras-lambda-rce-poc`
