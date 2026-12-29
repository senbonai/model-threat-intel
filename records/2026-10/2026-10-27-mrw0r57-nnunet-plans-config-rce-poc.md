+++
id = "2026-10-27-mrw0r57-nnunet-plans-config-rce-poc"
kind = "runtime-vulnerability"
title = "Research proof of concept on Hugging Face: mrw0r57/nnunet-plans-config-rce-poc"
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
product = "nnU-Net"
versions = "unknown"
ids = []

[[sources]]
url = "https://huggingface.co/mrw0r57/nnunet-plans-config-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A gated proof of concept for a software vulnerability under coordinated disclosure, and its name links it to the nnU-Net plans configuration. The card says the technical details are withheld. The page shows only a licence of other and no file list, so it gives no detail of the flaw.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/mrw0r57/nnunet-plans-config-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/mrw0r57/nnunet-plans-config-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README describes a different threat class from the record's category.

Kind and category changed on 2026-12-26 from malicious-model and MT-EXEC-DESERIALISE to runtime-vulnerability and MT-RUNNER-EXEC, under the operator's ruling on the archive's runtime flaw records. The README describes a flaw in the software, not a malicious model file. The affected versions are unknown. The nnU-Net advisory GHSA-63mx-j37w-gh59 (CVE-2026-44246) is a prompt injection in the project's issue triage workflow and does not describe a configuration flaw, so it is not attributed. The fixed version is left out.
