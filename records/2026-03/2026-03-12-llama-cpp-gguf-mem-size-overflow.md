+++
id = "2026-03-12-llama-cpp-gguf-mem-size-overflow"
kind = "runtime-vulnerability"
title = "Undersized heap allocation from an unchecked size sum in GGUF loading, bypassing an earlier fix (llama.cpp)"
date = 2026-03-12
date_precision = "day"
disclosed = 2026-03-12
added = 2026-12-25
category = ["MT-RUNNER-EXEC"]
layer = "runner"
severity = "high"
confidence = "A"
real_harm = "unknown"
poc = false
status = "unknown"
status_checked = 2026-12-25
disputed = false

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
+++

## Summary
A local attacker can give llama.cpp a GGUF file whose tensor sizes wrap a final size sum. The buffer comes out too small, and reading into it overflows the heap. The advisory says the per-tensor check from an earlier fix passes, so this flaw bypasses that fix. The advisory says the main model loading path is not affected, but tools that call the GGUF reader without deferred allocation are.

## Sources

- llama.cpp security advisory GHSA-3p4r-fq3f-q74v: https://github.com/ggml-org/llama.cpp/security/advisories/GHSA-3p4r-fq3f-q74v

## Corrections

None yet. The advisory names CVE-2025-53630 as the earlier fix that this bypasses.
