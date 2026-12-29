+++
id = "2026-10-27-johanwahyudi-lerobot-policy-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: johanwahyudi/lerobot-policy-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-LOADER-CODE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false

[[subjects]]
hub = "huggingface"
repo = "johanwahyudi/lerobot-policy-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/johanwahyudi/lerobot-policy-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A JSON policy config whose processor step names a process execution callable by class path. The loader imports and builds that callable only when the caller trusts remote code, so loading the policy with that trust runs a shell command.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/johanwahyudi/lerobot-policy-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found no code path in the file, so this record may not describe a threat.

Corrected on 2026-12-26 (Q-1073 and Q-1080): the earlier "not a threat" verdict was overturned by independent re-review. The category changes from MT-EXEC-DESERIALISE to MT-LOADER-CODE, because the file is plain JSON and the mechanism is a remote code import that the loader performs when trust is granted. Evidence at structure level: one processor step, a class path outside the library namespace, and an argument string with a shell flag set.
