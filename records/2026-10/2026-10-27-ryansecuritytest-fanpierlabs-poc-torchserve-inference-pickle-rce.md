+++
schema_version = 5
id = "2026-10-27-ryansecuritytest-fanpierlabs-poc-torchserve-inference-pickle-rce"
aliases = ["2026-10-27-ryansecuritytest-fanpierlabs-poc-torchserve-inference-pickle"]
kind = "malicious-model"
title = "Pickle server code execution proof of concept: ryansecuritytest-fanpierlabs/poc-torchserve-inference-pickle-rce"
public_line = "Proof of concept, said to let an attacker run code on a server that reads its input."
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
found_by = "ryansecuritytest-fanpierlabs"
source_type = "researcher-report"
model_name = "poc-torchserve-inference-pickle-rce"
format = ["pickle"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from ryansecuritytest-fanpierlabs/poc-torchserve-inference-pickle-rce."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "ryansecuritytest-fanpierlabs/poc-torchserve-inference-pickle-rce"
revision = "d7042fd2db0bc8ffe9baf26778a16b8b49b7d13f"

[[sources]]
url = "hxxps://huggingface[.]co/ryansecuritytest-fanpierlabs/poc-torchserve-inference-pickle-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/ryansecuritytest-fanpierlabs/poc-torchserve-inference-pickle-rce`
