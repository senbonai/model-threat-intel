+++
id = "2026-10-27-trtnx-dbgpt-flow-import-rce-poc"
kind = "runtime-vulnerability"
title = "Research proof of concept on Hugging Face: Trtnx/dbgpt-flow-import-rce-poc"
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
A proof of concept for DB GPT, an application rather than a model file, is reached through a flow import upload. The page calls it a private, gated proof of concept for a huntr vulnerability report, with access limited to the huntr triage bot. Its README says it targets DB GPT v0.8.0 and describes an unauthenticated upload endpoint that can lead to code execution on the host. The page shows no tags, and its contents section lists a proof of concept script, a provenance file and a sample run log, while the record names version 0.7.5.

## Sources

- GitHub Security Advisories, 2026-03-02: https://github.com/advisories/GHSA-3cpw-pmf6-39xg
- Hugging Face, 2026-10-27: https://huggingface.co/Trtnx/dbgpt-flow-import-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/Trtnx/dbgpt-flow-import-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README describes a different threat class from the record's category.

Kind and category changed on 2026-12-26 from malicious-model and MT-EXEC-DESERIALISE to runtime-vulnerability and MT-RUNNER-EXEC, under the operator's ruling on the archive's runtime flaw records. The README and the advisory describe a flaw in the application, not in a model file. The advisory names DB-GPT 0.7.5 and gives no range, so that version is the only one recorded. The advisory also says the vendor did not respond to the disclosure, so the fixed version is left out.

Severity changed on 2026-12-26 from critical to medium, to match the rating on the GitHub advisory page for GHSA-3cpw-pmf6-39xg, which is moderate. The archive records moderate as medium.
