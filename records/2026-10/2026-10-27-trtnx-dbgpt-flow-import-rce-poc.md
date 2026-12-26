+++
id = "2026-10-27-trtnx-dbgpt-flow-import-rce-poc"
kind = "runtime-vulnerability"
title = "Research proof of concept on Hugging Face: Trtnx/dbgpt-flow-import-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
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
product = "DB-GPT"
versions = "0.7.5"
ids = ["CVE-2026-3409", "GHSA-3cpw-pmf6-39xg"]

[[sources]]
url = "https://github.com/advisories/GHSA-3cpw-pmf6-39xg"
publisher = "GitHub Security Advisories"
published = 2026-03-02
primary = true

[[sources]]
url = "https://huggingface.co/Trtnx/dbgpt-flow-import-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = false
+++

## Summary
A gated proof of concept for a remote code execution flaw in DB GPT, an open source application for data and AI work, reached through its flow import endpoint. The public advisory says that a crafted import file leads the server to run code while it parses the file. The advisory names version 0.7.5 and gives no fixed release. The README describes a software flaw, not a model file that runs code when loaded, so the record's claim that a model file runs code on load is not supported.

## Sources

- GitHub Security Advisories, 2026-03-02: https://github.com/advisories/GHSA-3cpw-pmf6-39xg
- Hugging Face, 2026-10-27: https://huggingface.co/Trtnx/dbgpt-flow-import-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Trtnx/dbgpt-flow-import-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category.

Kind and category changed on 2026-12-26 from malicious-model and MT-EXEC-DESERIALISE to runtime-vulnerability and MT-RUNNER-EXEC, under the operator's ruling on the archive's runtime flaw records. The README and the advisory describe a flaw in the application, not in a model file. The advisory names DB-GPT 0.7.5 and gives no range, so that version is the only one recorded. The advisory also says the vendor did not respond to the disclosure, so the fixed version is left out.
