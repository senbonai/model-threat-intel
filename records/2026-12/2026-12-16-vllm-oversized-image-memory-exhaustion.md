+++
schema_version = 5
id = "2026-12-16-vllm-oversized-image-memory-exhaustion"
aliases = ["2026-12-16-github-com-advisories-ghsa-v267-gpq6-pvhv"]
kind = "runtime-vulnerability"
title = "vllm: oversized images can exhaust server memory"
public_line = "Oversized images can exhaust the memory of a vllm server and stop its service. Affects versions before 0.25.0, fixed in 0.25.0."
date = 2026-12-16
date_precision = "day"
disclosed = 2026-12-16
added = 2026-12-26
detected_at = 2026-12-26T00:21:07Z
modified_at = 2026-12-29T17:25:00Z
category = ["MT-RUNNER-MEMORY"]
layer = "runner"
severity = "high"
confidence = "A"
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
affected_who = "Users of vllm, versions before 0.25.0."
fixed_by = "fixed in 0.25.0"
score = "8.2"
cwe = ["CWE-409"]

[[affected]]
product = "vllm"
versions = "< 0.25.0"
fixed = "0.25.0"
ids = ["CVE-2026-59719", "GHSA-v267-gpq6-pvhv"]

[[sources]]
url = "https://github.com/advisories/GHSA-v267-gpq6-pvhv"
publisher = "GitHub Security Advisories"
published = 2026-12-16
primary = true

[[sources]]
url = "https://github.com/vllm-project/vllm/pull/47010"
publisher = "GitHub"
published = 2026-12-16
primary = false

[[sources]]
url = "https://github.com/vllm-project/vllm/commit/364ee36af1ed72a7ae3700b14db8099bc1b94e6c"
publisher = "GitHub"
published = 2026-12-16
primary = false

[[references]]
type = "advisory"
url = "https://github.com/advisories/GHSA-v267-gpq6-pvhv"

[[references]]
type = "advisory"
url = "https://github.com/vllm-project/vllm/security/advisories/GHSA-v267-gpq6-pvhv"

[[references]]
type = "fix"
url = "https://github.com/vllm-project/vllm/commit/364ee36af1ed72a7ae3700b14db8099bc1b94e6c"

[[references]]
type = "fix"
url = "https://github.com/vllm-project/vllm/pull/47010"

[[references]]
type = "release"
url = "https://github.com/vllm-project/vllm/releases/tag/v0.25.0"
+++

## Sources

- GitHub Security Advisories, 2026-12-16: https://github.com/advisories/GHSA-v267-gpq6-pvhv
- GitHub, 2026-12-16: https://github.com/vllm-project/vllm/pull/47010
- GitHub, 2026-12-16: https://github.com/vllm-project/vllm/commit/364ee36af1ed72a7ae3700b14db8099bc1b94e6c
