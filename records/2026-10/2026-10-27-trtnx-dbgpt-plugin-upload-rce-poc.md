+++
id = "2026-10-27-trtnx-dbgpt-plugin-upload-rce-poc"
kind = "runtime-vulnerability"
title = "Research proof of concept on Hugging Face: Trtnx/dbgpt-plugin-upload-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-RUNNER-EXEC"]
layer = "runner"
severity = "medium"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false

[[affected]]
product = "DB-GPT"
versions = "0.7.0"
ids = ["CVE-2025-51459", "GHSA-qx96-w4vc-fjw9"]

[[sources]]
url = "https://github.com/advisories/GHSA-qx96-w4vc-fjw9"
publisher = "GitHub Security Advisories"
published = 2025-07-22
primary = true

[[sources]]
url = "https://huggingface.co/Trtnx/dbgpt-plugin-upload-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = false
+++

## Summary
This record covers a proof of concept against DB GPT, an application rather than a model file, reached through a plugin upload endpoint. The page describes a gated, private proof of concept tied to a huntr report, which targets DB GPT v0.8.0. The page shows no tags, and its contents section lists plugin, sandbox log and provenance files, while the record names version 0.7.0.

## Sources

- GitHub Security Advisories, 2025-07-22: https://github.com/advisories/GHSA-qx96-w4vc-fjw9
- Hugging Face, 2026-10-27: https://huggingface.co/Trtnx/dbgpt-plugin-upload-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Trtnx/dbgpt-plugin-upload-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README describes a different threat class from the record's category.

Kind and category changed on 2026-12-26 from malicious-model and MT-EXEC-DESERIALISE to runtime-vulnerability and MT-RUNNER-EXEC, under the operator's ruling on the archive's runtime flaw records. The README and the advisory describe a flaw in the application, not in a model file. The advisory names DB-GPT 0.7.0 and gives no fixed release, so the fixed version is left out. The README describes an AST validator bypass, while the advisory describes the uploaded plugin code as unvalidated. Both point at the same upload path, and the record keeps the advisory's identifiers.

Severity changed on 2026-12-26 from critical to medium, to match the rating on the GitHub advisory page for GHSA-qx96-w4vc-fjw9, which is moderate. The archive records moderate as medium.
