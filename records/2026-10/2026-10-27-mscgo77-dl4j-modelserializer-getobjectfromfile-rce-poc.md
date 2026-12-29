+++
id = "2026-10-27-mscgo77-dl4j-modelserializer-getobjectfromfile-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: mscgo77/dl4j-modelserializer-getobjectfromfile-rce-poc"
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
repo = "mscgo77/dl4j-modelserializer-getobjectfromfile-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/mscgo77/dl4j-modelserializer-getobjectfromfile-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research proof of concept whose file is a zip holding one Java serialised object, read by the DL4J loader. The submitter claims that loading it runs code, and we have not run or verified that claim. The record was closed without a ruling, then reopened and reviewed by reading the file structure only.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/mscgo77/dl4j-modelserializer-getobjectfromfile-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review closed this record as not reviewable, because the repository held no evidence the review could read.

Corrected 2026-12-26 (Q-1074): the earlier closing as not reviewable had no operator ruling behind it, and no content of the record was read. The record is reopened, with its content review pending.

Corrected 2026-12-26 (Q-1074): content review. The file is a zip of 1,381 bytes with one folder, which holds one 2,030 byte entry. That entry begins with the Java serialisation stream header. The serialised object is therefore Java, not the serialised Python object the summary describes. The category MT-EXEC-DESERIALISE is kept. The code execution claim is the submitter's and was not run or verified here.

Corrected on 2026-12-26: the summary is rewritten to match the content review above.
