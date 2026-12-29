+++
schema_version = 5
id = "2025-02-06-glockr1-ballr7"
kind = "malicious-model"
title = "Malicious model on Hugging Face: glockr1/ballr7"
public_line = "Reported as malicious by ReversingLabs, said to run code when the file is loaded."
date = 2025-02-06
date_precision = "day"
disclosed = 2025-02-06
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "unknown"
poc = false
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "ReversingLabs"
source_type = "researcher-report"
model_name = "ballr7"
format = []
verdict = "malware"
finding_count = 1
affected_who = "Anyone who loads or runs files from glockr1/ballr7."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "glockr1/ballr7"

[[sources]]
url = "https://www.reversinglabs.com/blog/rl-identifies-malware-ml-model-hosted-on-hugging-face"
publisher = "ReversingLabs"
published = 2025-02-06
primary = true
+++

## Sources

- ReversingLabs, 2025-02-06: https://www.reversinglabs.com/blog/rl-identifies-malware-ml-model-hosted-on-hugging-face
