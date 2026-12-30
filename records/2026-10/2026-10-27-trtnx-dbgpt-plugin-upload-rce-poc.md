+++
schema_version = 5
id = "2026-10-27-trtnx-dbgpt-plugin-upload-rce-poc"
kind = "runtime-vulnerability"
title = "DB-GPT: Research proof of concept on Hugging Face: Trtnx/dbgpt-plugin-upload-rce-poc"
public_line = "A flaw in DB-GPT that can let an attacker run code. Affected versions: 0.7.0."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-RUNNER-EXEC"]
layer = "runner"
severity = "medium"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "GitHub Security Advisories"
source_type = "advisory"
model_name = ""
format = []
verdict = "vulnerable"
finding_count = 1
affected_who = "Users of DB-GPT, versions 0.7.0."
fixed_by = ""
score = "6.5"
cwe = ["CWE-77"]

[[affected]]
product = "DB-GPT"
versions = "0.7.0"
fixed = ""
ids = ["CVE-2025-51459", "GHSA-qx96-w4vc-fjw9"]

[[sources]]
url = "https://github.com/advisories/GHSA-qx96-w4vc-fjw9"
publisher = "GitHub Security Advisories"
published = 2025-07-22
primary = true

[[sources]]
url = "hxxps://huggingface[.]co/Trtnx/dbgpt-plugin-upload-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = false

[[references]]
type = "advisory"
url = "https://github.com/advisories/GHSA-qx96-w4vc-fjw9"

[[references]]
type = "advisory"
url = "https://nvd.nist.gov/vuln/detail/CVE-2025-51459"

[[references]]
type = "fix"
url = "https://github.com/eosphoros-ai/DB-GPT/pull/2649"
+++

## Sources

- GitHub Security Advisories, 2025-07-22: https://github.com/advisories/GHSA-qx96-w4vc-fjw9
- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/Trtnx/dbgpt-plugin-upload-rce-poc`
