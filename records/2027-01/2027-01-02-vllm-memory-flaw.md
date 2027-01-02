+++
schema_version = 5
id = "2027-01-02-vllm-memory-flaw"
kind = "runtime-vulnerability"
title = "vllm: Denial of service in vLLM video chat via unbounded fps parameter"
public_line = "A flaw in vllm that can crash the software or misuse its memory. Affected versions: >= 0.18.0, < 0.31.0. Fixed in 0.31.0."
date = 2027-01-02
date_precision = "day"
disclosed = 2027-01-02
added = 2027-01-02
detected_at = 2027-01-02T12:20:31Z
modified_at = 2027-01-02T12:20:31Z
category = ["MT-RUNNER-MEMORY"]
layer = "runner"
severity = "medium"
confidence = "B"
real_harm = "unknown"
poc = false
status = "unknown"
status_checked = 2027-01-02
disputed = false
found_by = "GitHub Security Advisories"
source_type = "advisory"
model_name = ""
format = []
verdict = "vulnerable"
finding_count = 1
affected_who = "Users of vllm, versions >= 0.18.0, < 0.31.0."
fixed_by = "fixed in 0.31.0"
score = "5.3"
cwe = ["CWE-400"]

[[affected]]
product = "vllm"
versions = ">= 0.18.0, < 0.31.0"
fixed = "0.31.0"
ids = ["GHSA-xg66-4vrq-cx95"]

[[sources]]
url = "https://github.com/vllm-project/vllm/security/advisories/GHSA-xg66-4vrq-cx95"
publisher = "GitHub Security Advisories"
published = 2027-01-02
primary = true

[[references]]
type = "advisory"
url = "https://github.com/vllm-project/vllm/security/advisories/GHSA-xg66-4vrq-cx95"
+++

## Sources

- GitHub Security Advisories, 2027-01-02: https://github.com/vllm-project/vllm/security/advisories/GHSA-xg66-4vrq-cx95
