+++
schema_version = 5
id = "2026-10-27-wolfpackarmy-keras-native-rce-poc"
kind = "malicious-model"
title = "Layer code proof of concept: WolfpackArmy/keras-native-rce-poc"
public_line = "Proof of concept, said to run code held in a model layer when the model is loaded."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-LAYER-CODE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2027-01-01
disputed = false
found_by = "WolfpackArmy"
source_type = "researcher-report"
model_name = "keras-native-rce-poc"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from WolfpackArmy/keras-native-rce-poc."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "WolfpackArmy/keras-native-rce-poc"

[[sources]]
url = "hxxps://huggingface[.]co/WolfpackArmy/keras-native-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/WolfpackArmy/keras-native-rce-poc`
