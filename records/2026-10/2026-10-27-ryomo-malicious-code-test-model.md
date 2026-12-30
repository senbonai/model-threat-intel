+++
schema_version = 5
id = "2026-10-27-ryomo-malicious-code-test-model"
kind = "malicious-model"
title = "Loader code proof of concept: ryomo/malicious-code-test-model"
public_line = "Proof of concept, said to run code from the repository when the model is loaded."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-LOADER-CODE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-29
disputed = false
found_by = "ryomo"
source_type = "researcher-report"
model_name = "malicious-code-test-model"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from ryomo/malicious-code-test-model."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "ryomo/malicious-code-test-model"

[[sources]]
url = "hxxps://huggingface[.]co/ryomo/malicious-code-test-model"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/ryomo/malicious-code-test-model`
