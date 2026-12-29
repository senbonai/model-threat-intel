+++
schema_version = 5
id = "2026-03-18-llama-cpp-gguf-tensor-size-overflow"
kind = "runtime-vulnerability"
title = "llama.cpp: heap overflow from GGUF tensor sizes"
public_line = "A crafted GGUF file can overflow memory in llama.cpp before b7437, which may allow code to run. Fixed in b7824."
date = 2026-03-18
date_precision = "day"
disclosed = 2026-03-18
added = 2026-12-25
detected_at = 2026-12-25T21:41:25Z
modified_at = 2026-12-29T17:25:00Z
category = ["MT-RUNNER-EXEC"]
layer = "runner"
severity = "high"
confidence = "A"
real_harm = "unknown"
poc = false
status = "unknown"
status_checked = 2026-12-25
disputed = false
found_by = "llama.cpp project, GitHub security advisory"
source_type = "advisory"
model_name = ""
format = []
verdict = "vulnerable"
finding_count = 1
affected_who = "Users of llama.cpp, versions earlier than b7437."
fixed_by = "fixed in b7824"
score = "7.8"
cwe = ["CWE-122", "CWE-190"]

[[affected]]
product = "llama.cpp"
versions = "earlier than b7437"
fixed = "b7824"
ids = ["CVE-2026-33298", "GHSA-96jg-mvhq-q7q7"]

[[sources]]
url = "https://github.com/ggml-org/llama.cpp/security/advisories/GHSA-96jg-mvhq-q7q7"
publisher = "llama.cpp project, GitHub security advisory"
published = 2026-03-18
primary = true

[[references]]
type = "advisory"
url = "https://github.com/ggml-org/llama.cpp/security/advisories/GHSA-96jg-mvhq-q7q7"
+++

## Sources

- llama.cpp project, GitHub security advisory, 2026-03-18: https://github.com/ggml-org/llama.cpp/security/advisories/GHSA-96jg-mvhq-q7q7
