+++
schema_version = 5
id = "2026-10-27-mrw0r57-deeppavlov-config-classname-rce-poc"
kind = "runtime-vulnerability"
title = "DeepPavlov: Research proof of concept on Hugging Face: mrw0r57/deeppavlov-config-classname-rce-poc"
public_line = "A flaw in DeepPavlov that can let an attacker run code. Affected versions: up to 1.7.0."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:25:00Z
category = ["MT-RUNNER-EXEC"]
layer = "runner"
severity = "low"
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
affected_who = "Users of DeepPavlov, versions up to 1.7.0."
fixed_by = ""
score = "6.3"
cwe = ["CWE-74"]

[[affected]]
product = "DeepPavlov"
versions = "up to 1.7.0"
fixed = ""
ids = ["CVE-2026-112098", "GHSA-689p-q639-9r39"]

[[sources]]
url = "https://github.com/advisories/GHSA-689p-q639-9r39"
publisher = "GitHub Security Advisories"
published = 2026-10-19
primary = true

[[sources]]
url = "https://huggingface.co/mrw0r57/deeppavlov-config-classname-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = false

[[references]]
type = "advisory"
url = "https://github.com/advisories/GHSA-689p-q639-9r39"

[[references]]
type = "advisory"
url = "https://nvd.nist.gov/vuln/detail/CVE-2026-112098"
+++

## Sources

- GitHub Security Advisories, 2026-10-19: https://github.com/advisories/GHSA-689p-q639-9r39
- Hugging Face, 2026-10-27: https://huggingface.co/mrw0r57/deeppavlov-config-classname-rce-poc
