+++
id = "2026-10-27-cyberwawa-dl4j-deserialization-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: cyberwawa/dl4j-deserialization-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-EXEC-DESERIALISE", "MT-ARCHIVE-TRAVERSAL"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-28
disputed = false
schema_version = 3

[[subjects]]
hub = "huggingface"
repo = "cyberwawa/dl4j-deserialization-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/cyberwawa/dl4j-deserialization-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research proof of concept on Hugging Face, loaded by us in isolation with no network. Its DL4J archive carries placeholder Java serialised data with no working gadget, so nothing ran. Its compressed tar holds entry names that climb out of the target folder, and DL4J tried to write outside that folder.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/cyberwawa/dl4j-deserialization-rce-poc
- Hugging Face README and file listing, read 2026-12-26: https://huggingface.co/cyberwawa/dl4j-deserialization-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. README review on 2026-12-26: the README supports the record's claim. Reviewed by Senbonzakura on 2026-12-28 from the repository files. The category moved from MT-EXEC-DESERIALISE to MT-EXEC-DESERIALISE, MT-ARCHIVE-TRAVERSAL. Method: files read, then loaded in isolation on a throwaway virtual machine with outbound network cut. Outcome: With DL4J 1.0.0-M2.1 the zip ran no code, and the tar made DL4J attempt a write outside the target folder. Containment: contained, nothing the file did reached outside the isolation.
