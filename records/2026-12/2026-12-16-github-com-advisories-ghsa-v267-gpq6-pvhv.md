+++
id = "2026-12-16-github-com-advisories-ghsa-v267-gpq6-pvhv"
kind = "runtime-vulnerability"
title = "vllm: Oversized images can exhaust server memory and disrupt service"
date = 2026-12-16
date_precision = "day"
disclosed = 2026-12-16
added = 2026-12-26
category = ["MT-RUNNER-MEMORY"]
layer = "runner"
severity = "high"
confidence = "A"
real_harm = "unknown"
poc = false
status = "unknown"
status_checked = 2026-12-26
disputed = false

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
+++

## Summary
vllm: Oversized images can exhaust server memory and disrupt service

## Sources

- GitHub Security Advisories: https://github.com/advisories/GHSA-v267-gpq6-pvhv
- GitHub: https://github.com/vllm-project/vllm/pull/47010
- GitHub: https://github.com/vllm-project/vllm/commit/364ee36af1ed72a7ae3700b14db8099bc1b94e6c

## Corrections

None yet.
