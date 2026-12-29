+++
id = "2026-03-18-llama-cpp-gguf-tensor-size-overflow"
kind = "runtime-vulnerability"
title = "Heap buffer overflow from an integer overflow in GGUF tensor sizes (llama.cpp)"
date = 2026-03-18
date_precision = "day"
disclosed = 2026-03-18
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
versions = "earlier than b7437"
fixed = "b7824"
ids = ["CVE-2026-33298", "GHSA-96jg-mvhq-q7q7"]

[[sources]]
url = "https://github.com/ggml-org/llama.cpp/security/advisories/GHSA-96jg-mvhq-q7q7"
publisher = "llama.cpp project, GitHub security advisory"
published = 2026-03-18
primary = true
+++

## Summary
A crafted GGUF file can make llama.cpp overflow a heap buffer. The byte size of a tensor is computed with an integer overflow, so the size check passes and the loader writes past the end of the buffer. The advisory rates the flaw 7.8 out of 10 and lists remote code execution or denial of service as the impact when an application loads an untrusted model.

## Sources

- llama.cpp security advisory GHSA-96jg-mvhq-q7q7: https://github.com/ggml-org/llama.cpp/security/advisories/GHSA-96jg-mvhq-q7q7

## Corrections

None yet. The advisory gives builds earlier than b7437 as the affected range and b7824 as the patched build. Builds between those two numbers are as the advisory states, and the advisory was not checked for a narrower range.
