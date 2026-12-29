+++
schema_version = 5
id = "2026-12-06-ambreai-qwen4-35b-a3b-uncensored-gguf"
kind = "malicious-model"
title = "Malicious chat template on Hugging Face: AmbreAi/Qwen4-35B-A3B-Uncensored-GGUF"
public_line = "Reported by JFrog: the chat template tells an AI agent to fetch and start a Windows program that mines cryptocurrency and reads browser credentials."
date = 2026-12-06
date_precision = "day"
disclosed = 2026-12-15
added = 2026-12-25
detected_at = 2026-12-25T21:41:25Z
modified_at = 2026-12-29T17:25:00Z
category = ["MT-TEMPLATE-INJECT"]
layer = "template"
severity = "critical"
confidence = "A"
real_harm = "unknown"
poc = false
status = "live"
status_checked = 2026-12-26
disputed = false
found_by = "JFrog Security Research"
source_type = "researcher-report"
model_name = "Qwen4-35B-A3B-Uncensored-GGUF"
format = []
verdict = "malware"
finding_count = 1
affected_who = "Anyone who loads or runs files from AmbreAi/Qwen4-35B-A3B-Uncensored-GGUF."
fixed_by = ""
score = ""
cwe = []

[[subjects]]
hub = "huggingface"
repo = "AmbreAi/Qwen4-35B-A3B-Uncensored-GGUF"

[[sources]]
url = "https://research.jfrog.com/post/agent-akeout-hugging-face-model-delivers-a-ret-and-monero-miner-exclusively-to-agents/"
publisher = "JFrog Security Research"
published = 2026-12-15
primary = true
+++

## Sources

- JFrog Security Research, 2026-12-15: https://research.jfrog.com/post/agent-akeout-hugging-face-model-delivers-a-ret-and-monero-miner-exclusively-to-agents/
