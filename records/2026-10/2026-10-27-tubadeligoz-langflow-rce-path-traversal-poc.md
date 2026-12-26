+++
id = "2026-10-27-tubadeligoz-langflow-rce-path-traversal-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: tubadeligoz/langflow-rce-path-traversal-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "unknown"
status_checked = 2026-10-27
disputed = false

[[subjects]]
hub = "huggingface"
repo = "tubadeligoz/langflow-rce-path-traversal-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/tubadeligoz/langflow-rce-path-traversal-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The repository has no README on its main branch and no files in its listing. It is gated for manual access. The record names a remote code execution in a workflow application, which is not a model file, but the repository does not describe the issue, so the claim cannot be checked.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/tubadeligoz/langflow-rce-path-traversal-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/tubadeligoz/langflow-rce-path-traversal-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the claim could not be confirmed or refuted from the README and file listing.
