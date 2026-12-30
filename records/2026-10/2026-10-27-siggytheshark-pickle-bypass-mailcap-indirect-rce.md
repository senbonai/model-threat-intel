+++
schema_version = 5
id = "2026-10-27-siggytheshark-pickle-bypass-mailcap-indirect-rce"
kind = "malicious-model"
title = "Pickle code execution proof of concept: SiggytheShark/pickle-bypass-mailcap-indirect-rce"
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
found_by = "SiggytheShark"
source_type = "researcher-report"
model_name = "pickle-bypass-mailcap-indirect-rce"
format = ["pickle"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from SiggytheShark/pickle-bypass-mailcap-indirect-rce."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "SiggytheShark/pickle-bypass-mailcap-indirect-rce"
revision = "5dec95c22b9eca43d58a65260c1cd2e9ffc9ebae"

[[sources]]
url = "hxxps://huggingface[.]co/SiggytheShark/pickle-bypass-mailcap-indirect-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/SiggytheShark/pickle-bypass-mailcap-indirect-rce`
