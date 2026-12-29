+++
id = "2026-10-27-mrw0r57-deeppavlov-config-classname-rce-poc"
kind = "runtime-vulnerability"
title = "Research proof of concept on Hugging Face: mrw0r57/deeppavlov-config-classname-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-RUNNER-EXEC"]
layer = "runner"
severity = "low"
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
A gated proof of concept for a software vulnerability under coordinated disclosure, with its technical details withheld. The card calls it a software vulnerability. The name points to DeepPavlov configuration class handling, but the page gives no further detail and shows no tags and no file list.

## Sources

- GitHub Security Advisories, 2026-10-19: https://github.com/advisories/GHSA-689p-q639-9r39
- Hugging Face, 2026-10-27: https://huggingface.co/mrw0r57/deeppavlov-config-classname-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/mrw0r57/deeppavlov-config-classname-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README describes a different threat class from the record's category.

Kind and category changed on 2026-12-26 from malicious-model and MT-EXEC-DESERIALISE to runtime-vulnerability and MT-RUNNER-EXEC, under the operator's ruling on the archive's runtime flaw records. The README and the advisory describe a flaw in the software, not a malicious model file. The affected versions come from the GitHub advisory, which covers DeepPavlov up to 1.7.0. The advisory names no fixed release, so the fixed version is left out. The link between this repository and the advisory is by component and wording.

Severity changed on 2026-12-26 from critical to low, to match the rating on the GitHub advisory page for GHSA-689p-q639-9r39, which is low.
