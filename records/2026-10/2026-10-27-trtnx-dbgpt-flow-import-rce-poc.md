+++
schema_version = 5
id = "2026-10-27-trtnx-dbgpt-flow-import-rce-poc"
kind = "runtime-vulnerability"
title = "DB-GPT: Research proof of concept on Hugging Face: Trtnx/dbgpt-flow-import-rce-poc"
public_line = "A flaw in DB-GPT that can let an attacker run code. Affected versions: 0.7.5."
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
affected_who = "Users of DB-GPT, versions 0.7.5."
fixed_by = ""
score = "7.3"
cwe = ["CWE-74"]

[[affected]]
product = "DB-GPT"
versions = "0.7.5"
fixed = ""
ids = ["CVE-2026-3409", "GHSA-3cpw-pmf6-39xg"]

[[sources]]
url = "https://github.com/advisories/GHSA-3cpw-pmf6-39xg"
publisher = "GitHub Security Advisories"
published = 2026-03-02
primary = true

[[sources]]
url = "hxxps://huggingface[.]co/Trtnx/dbgpt-flow-import-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = false

[[references]]
type = "advisory"
url = "https://github.com/advisories/GHSA-3cpw-pmf6-39xg"

[[references]]
type = "advisory"
url = "https://nvd.nist.gov/vuln/detail/CVE-2026-3409"
+++

## Sources

- GitHub Security Advisories, 2026-03-02: https://github.com/advisories/GHSA-3cpw-pmf6-39xg
- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/Trtnx/dbgpt-flow-import-rce-poc`
