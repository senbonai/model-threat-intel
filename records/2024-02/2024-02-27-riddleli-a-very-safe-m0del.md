+++
schema_version = 5
id = "2024-02-27-riddleli-a-very-safe-m0del"
kind = "malicious-model"
title = "Code execution proof of concept: RiddleLi/a-very-safe-m0del"
public_line = "Proof of concept, said to run code when the file is loaded."
date = 2024-02-27
date_precision = "day"
disclosed = 2024-02-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:25:00Z
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-29
disputed = false
found_by = "JFrog"
source_type = "researcher-report"
model_name = "a-very-safe-m0del"
format = []
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from RiddleLi/a-very-safe-m0del."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "RiddleLi/a-very-safe-m0del"

[[sources]]
url = "https://jfrog.com/blog/data-scientists-targeted-by-malicious-hugging-face-ml-models-with-silent-backdoor/"
publisher = "JFrog"
published = 2024-02-27
primary = true
+++

## Sources

- JFrog, 2024-02-27: https://jfrog.com/blog/data-scientists-targeted-by-malicious-hugging-face-ml-models-with-silent-backdoor/
