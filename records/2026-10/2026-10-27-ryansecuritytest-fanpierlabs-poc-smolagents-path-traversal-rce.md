+++
schema_version = 5
id = "2026-10-27-ryansecuritytest-fanpierlabs-poc-smolagents-path-traversal-rce"
aliases = ["2026-10-27-ryansecuritytest-fanpierlabs-poc-smolagents-path-traversal-r"]
kind = "malicious-model"
title = "Code execution proof of concept: ryansecuritytest-fanpierlabs/poc-smolagents-path-traversal-rce"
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
status_checked = 2026-12-29
disputed = false
found_by = "ryansecuritytest-fanpierlabs"
source_type = "researcher-report"
model_name = "poc-smolagents-path-traversal-rce"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from ryansecuritytest-fanpierlabs/poc-smolagents-path-traversal-rce."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "ryansecuritytest-fanpierlabs/poc-smolagents-path-traversal-rce"

[[sources]]
url = "hxxps://huggingface[.]co/ryansecuritytest-fanpierlabs/poc-smolagents-path-traversal-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/ryansecuritytest-fanpierlabs/poc-smolagents-path-traversal-rce`
