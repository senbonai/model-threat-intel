+++
id = "2026-12-24-github-com-vllm-project-vllm-security-advisories-ghsa-4jj7-2w2g-6q68"
kind = "runtime-vulnerability"
title = "Request-controlled no-repeat n-gram parameters in the DeepSeek-OCR logits processor cause superlinear decode-CPU denial of service"
date = 2026-12-24
date_precision = "day"
disclosed = 2026-12-24
added = 2026-12-26
category = ["MT-RUNNER-MEMORY"]
layer = "runner"
severity = "medium"
confidence = "B"
real_harm = "unknown"
poc = false
status = "unknown"
status_checked = 2026-12-26
disputed = false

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
+++

## Summary
Request-controlled no-repeat n-gram parameters in the DeepSeek-OCR logits processor cause superlinear decode-CPU denial of service

## Sources

- GitHub Security Advisories: https://github.com/vllm-project/vllm/security/advisories/GHSA-4jj7-2w2g-6q68

## Corrections

None yet.
