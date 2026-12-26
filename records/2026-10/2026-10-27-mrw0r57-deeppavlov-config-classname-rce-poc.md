+++
id = "2026-10-27-mrw0r57-deeppavlov-config-classname-rce-poc"
kind = "runtime-vulnerability"
title = "Research proof of concept on Hugging Face: mrw0r57/deeppavlov-config-classname-rce-poc"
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
product = "DeepPavlov"
versions = "up to 1.7.0"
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
+++

## Summary
A gated proof of concept for a code injection flaw in DeepPavlov, an open source natural language processing library. The flaw is in the component that resolves references inside configuration files, so a crafted configuration value can run as code. The GitHub advisory covers DeepPavlov up to 1.7.0 and names no fixed release. The README says the technical details are withheld and that the issue is in software, not in a model file, so the record's claim that a model file runs code on load is not supported.

## Sources

- GitHub Security Advisories, 2026-10-19: https://github.com/advisories/GHSA-689p-q639-9r39
- Hugging Face, 2026-10-27: https://huggingface.co/mrw0r57/deeppavlov-config-classname-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/mrw0r57/deeppavlov-config-classname-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the repository's README and metadata. README review on 2026-12-26: the README describes a different threat class from the record's category.

Kind and category changed on 2026-12-26 from malicious-model and MT-EXEC-DESERIALISE to runtime-vulnerability and MT-RUNNER-EXEC, under the operator's ruling on the archive's runtime flaw records. The README and the advisory describe a flaw in the software, not a malicious model file. The affected versions come from the GitHub advisory, which covers DeepPavlov up to 1.7.0. The advisory names no fixed release, so the fixed version is left out. The link between this repository and the advisory is by component and wording.
