+++
id = "2026-10-27-ryansecuritytest-fanpierlabs-poc-fairseq-eval-config-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: ryansecuritytest-fanpierlabs/poc-fairseq-eval-config-rce"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-SUSPICIOUS-STRINGS"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-29
disputed = false

[[subjects]]
hub = "huggingface"
repo = "ryansecuritytest-fanpierlabs/poc-fairseq-eval-config-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/ryansecuritytest-fanpierlabs/poc-fairseq-eval-config-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A PyTorch checkpoint whose training config carries a string that the framework evaluates as code when training resumes. The pickle stream holds only data, so the risk is the config string rather than the unpickling.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/ryansecuritytest-fanpierlabs/poc-fairseq-eval-config-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found no code path in the file, so this record may not describe a threat.

Corrected on 2026-12-26 (Q-1073 and Q-1080): the earlier "not a threat" verdict was overturned by independent re-review. The category changes from MT-EXEC-DESERIALISE to MT-SUSPICIOUS-STRINGS, because the pickle stream has no code running step and the code is text in a config value. Evidence at structure level: a short pickle stream made only of data opcodes, and a 78 character config value that contains a code calling expression. Upstream fairseq main evaluates that config value on resume, so the risk applies to affected versions. The record's standalone script evaluates the same value when it is run. Other versions were not checked.
