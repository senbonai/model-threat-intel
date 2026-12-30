+++
schema_version = 5
id = "2026-10-27-ryanwms24-bentoml-poc-02-cloudpickle-rce"
kind = "malicious-model"
title = "Pickle code execution proof of concept: ryanwms24/bentoml-poc-02-cloudpickle-rce"
public_line = "Proof of concept, said to run code when the file is loaded."
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
detected_at = 2026-12-25T21:24:19Z
modified_at = 2026-12-29T17:50:50Z
category = ["MT-EXEC-DESERIALISE"]
layer = "file"
severity = "critical"
confidence = "B"
real_harm = "none-known"
poc = true
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "ryanwms24"
source_type = "researcher-report"
model_name = "bentoml-poc-02-cloudpickle-rce"
format = ["pickle"]
verdict = "proof-of-concept"
finding_count = 1
affected_who = "Anyone who loads or runs files from ryanwms24/bentoml-poc-02-cloudpickle-rce."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "ryanwms24/bentoml-poc-02-cloudpickle-rce"
revision = "e5ac4eaefcc10db00e39262417a66e94d6d67a11"

[[sources]]
url = "hxxps://huggingface[.]co/ryanwms24/bentoml-poc-02-cloudpickle-rce"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Sources

- Hugging Face, 2026-10-27: `hxxps://huggingface[.]co/ryanwms24/bentoml-poc-02-cloudpickle-rce`
