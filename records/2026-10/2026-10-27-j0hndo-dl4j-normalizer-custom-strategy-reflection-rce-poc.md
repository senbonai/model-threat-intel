+++
id = "2026-10-27-j0hndo-dl4j-normalizer-custom-strategy-reflection-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: j0hndo/dl4j-normalizer-custom-strategy-reflection-rce-poc"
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
status_checked = 2026-12-28
disputed = false
schema_version = 3

[[subjects]]
hub = "huggingface"
repo = "j0hndo/dl4j-normalizer-custom-strategy-reflection-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/j0hndo/dl4j-normalizer-custom-strategy-reflection-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A research proof of concept on Hugging Face, loaded by us in isolation with no network. A short normaliser file names a Java class, and DL4J 1.0.0-M2.1 loads and creates that class while restoring it. With the repository's marker class present, the class ran before DL4J raised an error.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/j0hndo/dl4j-normalizer-custom-strategy-reflection-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim. Reviewed by Senbonzakura on 2026-12-28 from the repository files. Method: files read, then loaded in isolation on a throwaway virtual machine with outbound network cut. Outcome: With DL4J 1.0.0-M2.1 the marker class ran during the restore. Harm needs a suitable class on the classpath of whoever loads the file. Containment: contained, nothing the file did reached outside the isolation.
