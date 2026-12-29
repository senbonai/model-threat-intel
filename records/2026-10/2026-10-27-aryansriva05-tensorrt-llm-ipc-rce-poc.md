+++
id = "2026-10-27-aryansriva05-tensorrt-llm-ipc-rce-poc"
kind = "runtime-vulnerability"
title = "Research proof of concept on Hugging Face: aryansriva05/TensorRT-LLM-IPC-RCE-PoC"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-RUNNER-EXEC"]
layer = "runner"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false

[[affected]]
product = "NVIDIA TensorRT-LLM (launcher for multiple GPUs and nodes)"
versions = "unknown"
ids = []

[[sources]]
url = "https://huggingface.co/aryansriva05/TensorRT-LLM-IPC-RCE-PoC"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A vulnerability report on an unauthenticated remote code execution flaw in the launcher for multiple GPUs and nodes in NVIDIA's TensorRT-LLM, which the report says affects mgmn_leader_node.py. It describes a flaw in software rather than in a model file. The tags shown are security and vulnerability-report, and the only file named is mpi_session.py. The page says the repository is gated and its files need the conditions accepted.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/aryansriva05/TensorRT-LLM-IPC-RCE-PoC
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/aryansriva05/TensorRT-LLM-IPC-RCE-PoC

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README describes a different threat class from the record's category.

Kind and category changed on 2026-12-26 from malicious-model and MT-EXEC-DESERIALISE to runtime-vulnerability and MT-RUNNER-EXEC, under the operator's ruling on the archive's runtime flaw records. The README and the sources describe a flaw in the software, not a malicious model file. The affected versions are unknown: NVIDIA's advisory for CVE-2025-23254 (https://github.com/advisories/GHSA-4485-mg4q-xjgv) describes a local access flaw in the Python executor and does not match the launcher flaw the README describes, so it is not attributed. The fixed version is left out.
