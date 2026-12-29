+++
id = "2026-10-27-lian21-h2o-binary-deserialization-rce"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: LIAN21/h2o-binary-deserialization-rce"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "low"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = true
schema_version = 2

[[subjects]]
hub = "huggingface"
repo = "LIAN21/h2o-binary-deserialization-rce"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/LIAN21/h2o-binary-deserialization-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true

[indicators.file]
sha256 = [
  "117fe3594c9b4e1e919310461beffaac536e60b4ccf904295a7d0acf6c3b7295",
  "67b143e3ca9c99f9ba9cfa223a66baab37bfe9b5dbf2a38ea7d7f9d72ddf7f52",
]
+++

## Summary
> Warning: this record is disputed. The claim that a model runs code when it is loaded is unverified.

The repository holds no model file. It holds only a zip file encrypted with AES-256, and the password is not published. The claim that a model runs code when it is loaded is therefore unverified.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/LIAN21/h2o-binary-deserialization-rce

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review closed this record as not reviewable, because the repository held no evidence the review could read.

Corrected 2026-12-26 (Q-1074): the earlier closing as not reviewable had no operator ruling behind it, and no content of the record was read. The record is reopened, with its content review pending.

Corrected 2026-12-26 (Q-1074): content review. The repository holds no model file. It is a zip of three entries (a write up, a Python script and a Java tool archive), and all three are AES encrypted, so their contents cannot be read. The category MT-EXEC-DESERIALISE is therefore not supported by any file that could be read. Withdrawal is recommended, pending an operator ruling. The category is unchanged until that ruling.

Corrected 2026-12-26 (Q-1101): the record is kept live and marked disputed, and its severity changes from critical to low. It is not withdrawn, and the category MT-EXEC-DESERIALISE is kept as the claim under dispute.

Recorded 2026-12-26 (Q-1101): what was found in the repository LIAN21/h2o-binary-deserialization-rce. At the current main revision 7c37df63 the file huntr.zip is 53,861,297 bytes, with sha256 117fe3594c9b4e1e919310461beffaac536e60b4ccf904295a7d0acf6c3b7295. It has four entries: the directory huntr/, huntr/h2o_rce_en.md (20,039 bytes, CRC 6221ee69), huntr/h2o_rce_en.py (14,716 bytes, CRC 80c1b1c7) and huntr/ysoserial-all.jar (59,525,376 bytes, CRC 040bbd33). The three files are encrypted with WinZip AE-1 AES-256. An earlier revision, 0b2ab4a3, since deleted, held a zip of 12,033 bytes with sha256 67b143e3ca9c99f9ba9cfa223a66baab37bfe9b5dbf2a38ea7d7f9d72ddf7f52. It held the same .md and .py files, with the same CRCs, and no jar. The jar arrived in the later upload. The name of the jar matches a public generator of Java deserialisation payloads. Nothing was decrypted or run. The model card and the commit messages are empty or hold only a licence.
