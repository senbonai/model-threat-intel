+++
schema_version = 5
id = "2026-03-12-llama-cpp-gguf-mem-size-overflow"
kind = "runtime-vulnerability"
title = "llama.cpp: heap overflow in GGUF loading bypasses an earlier fix"
public_line = "A crafted GGUF file can overflow memory in llama.cpp b8145 and earlier. Fixed in b8146."
date = 2026-03-12
date_precision = "day"
disclosed = 2026-03-12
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
affected_who = "Users of llama.cpp, versions b8145 and earlier."
fixed_by = "fixed in b8146"
score = "7.8"
cwe = ["CWE-122", "CWE-190"]

[[affected]]
product = "llama.cpp"
versions = "b8145 and earlier"
fixed = "b8146"
ids = ["CVE-2026-27940", "GHSA-3p4r-fq3f-q74v"]

[[sources]]
url = "https://github.com/ggml-org/llama.cpp/security/advisories/GHSA-3p4r-fq3f-q74v"
publisher = "llama.cpp project, GitHub security advisory"
published = 2026-03-12
primary = true

[[references]]
type = "advisory"
url = "https://github.com/ggml-org/llama.cpp/security/advisories/GHSA-3p4r-fq3f-q74v"
+++

## Sources

- llama.cpp project, GitHub security advisory, 2026-03-12: https://github.com/ggml-org/llama.cpp/security/advisories/GHSA-3p4r-fq3f-q74v
