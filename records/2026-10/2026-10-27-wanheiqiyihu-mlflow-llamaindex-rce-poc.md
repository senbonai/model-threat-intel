+++
id = "2026-10-27-wanheiqiyihu-mlflow-llamaindex-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: wanheiqiyihu/mlflow-llamaindex-rce-poc"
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
repo = "wanheiqiyihu/mlflow-llamaindex-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/wanheiqiyihu/mlflow-llamaindex-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A proof of concept involving MLflow lives in the repository wanheiqiyihu/mlflow-llamaindex-rce-poc. The card describes it as a security research submission for a huntr model file report, and says that loading the model through MLflow's pyfunc loader can run code via an unvalidated module import. The included payload only writes a marker file, and the page shows the tags security-research and proof-of-concept. The repository is gated, so its files are not listed.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/wanheiqiyihu/mlflow-llamaindex-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was assigned automatically from the record name and has not been reviewed by a person. Summary rewritten on 2026-12-26 from the cited Hugging Face repository page. The page description supports the claim.
