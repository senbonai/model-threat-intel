+++
id = "2026-10-27-enigmaconsultant-huntr-poc-torch-package-extern-unpickle-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: EnigmaConsultant/huntr-poc-torch-package-extern-unpickle-rce"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-EXEC-DESERIALISE"]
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
repo = "EnigmaConsultant/huntr-poc-torch-package-extern-unpickle-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/EnigmaConsultant/huntr-poc-torch-package-extern-unpickle-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
The torch.package importer in PyTorch uses a pickle reader that does not apply the restrictions torch.load applies, which the card calls a deserialisation flaw in library code. According to the card, the importer's pickle loader does not apply the restrictions that torch.load applies by default, so a crafted archive can run operating system commands. The card classes it as CWE-502, includes a remediation section and notes that maintainers may treat this as expected behaviour for trusted packages. The card names several archive files and a marker file, though no full file tree is shown, and the repository is gated.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/EnigmaConsultant/huntr-poc-torch-package-extern-unpickle-rce
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/EnigmaConsultant/huntr-poc-torch-package-extern-unpickle-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim.
