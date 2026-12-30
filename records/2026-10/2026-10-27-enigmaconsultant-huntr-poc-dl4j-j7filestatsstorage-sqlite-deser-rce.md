+++
schema_version = 5
id = "2026-10-27-enigmaconsultant-huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce"
aliases = ["2026-10-27-enigmaconsultant-huntr-poc-dl4j-j7filestatsstorage-sqlite-de"]
kind = "malicious-model"
title = "Code execution proof of concept: EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce"
public_line = "Proof of concept, said to run code when the file is loaded."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "EnigmaConsultant"
source_type = "researcher-report"
model_name = "huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce"
revision = "fd9873377808336689c1cdad0c3ba224cf4b9def"

[[sources]]
url = "hxxps://huggingface[.]co/EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/EnigmaConsultant/huntr-poc-dl4j-j7filestatsstorage-sqlite-deser-rce`
