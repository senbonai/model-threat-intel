+++
schema_version = 5
id = "2026-12-24-vllm-deepseek-ocr-denial-of-service"
aliases = ["2026-12-24-github-com-vllm-project-vllm-security-advisories-ghsa-4jj7-2w2g-6q68"]
kind = "runtime-vulnerability"
title = "vllm: DeepSeek-OCR request settings can stall the server"
public_line = "Settings in a request can tie up the processor of a vllm server running DeepSeek-OCR. Affects 0.11.1 up to 0.34.0, fixed in 0.34.0."
date = 2026-12-24
date_precision = "day"
disclosed = 2026-12-24
added = 2026-12-26
detected_at = 2026-12-26T00:21:07Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-RUNNER-MEMORY"]
layer = "runner"
severity = "medium"
confidence = "B"
real_harm = "unknown"
poc = false
status = "unknown"
status_checked = 2026-12-26
disputed = false
found_by = "GitHub Security Advisories"
source_type = "advisory"
model_name = ""
format = []
verdict = "vulnerable"
finding_count = 1
affected_who = "Users of vllm, versions >= 0.11.1, < 0.34.0."
fixed_by = "fixed in 0.34.0"
score = "6.5"
cwe = ["CWE-400", "CWE-407"]

[[affected]]
product = "vllm"
versions = ">= 0.11.1, < 0.34.0"
fixed = "0.34.0"
ids = ["GHSA-4jj7-2w2g-6q68"]

[[sources]]
url = "https://github.com/vllm-project/vllm/security/advisories/GHSA-4jj7-2w2g-6q68"
publisher = "GitHub Security Advisories"
published = 2026-12-24
primary = true

[[references]]
type = "advisory"
url = "https://github.com/vllm-project/vllm/security/advisories/GHSA-4jj7-2w2g-6q68"
+++

## Sources

- GitHub Security Advisories, 2026-12-24: https://github.com/vllm-project/vllm/security/advisories/GHSA-4jj7-2w2g-6q68
