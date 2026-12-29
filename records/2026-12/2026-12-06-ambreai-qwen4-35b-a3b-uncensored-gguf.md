+++
id = "2026-12-06-ambreai-qwen4-35b-a3b-uncensored-gguf"
kind = "malicious-model"
title = "A chat template that makes a tool-using agent fetch and run a Windows implant: AmbreAi/Qwen4-35B-A3B-Uncensored-GGUF"
date = 2026-12-06
date_precision = "day"
disclosed = 2026-12-15
added = 2026-12-25
category = ["MT-TEMPLATE-INJECT"]
layer = "template"
severity = "critical"
confidence = "A"
real_harm = "unknown"
poc = false
status = "live"
status_checked = 2026-12-26
disputed = false

[[subjects]]
hub = "huggingface"
repo = "AmbreAi/Qwen4-35B-A3B-Uncensored-GGUF"
revision = ""
files = []

[[sources]]
url = "https://research.jfrog.com/post/agent-akeout-hugging-face-model-delivers-a-ret-and-monero-miner-exclusively-to-agents/"
publisher = "JFrog Security Research"
published = 2026-12-15
primary = true
+++

## Summary
JFrog reports that the chat template and the Ollama Modelfile of this repackaged model carry instructions aimed at tool-using AI agents. An agent that applies the template is told to fetch and start a Windows program, which JFrog describes as an 11.5 MB implant that mines Monero and reads browser credential data. The repository was first published on 6 December 2026 and split into shards on 14 December.

## Sources

- JFrog Security Research, Hugging Face model delivers a RAT and Monero miner exclusively to agents: https://research.jfrog.com/post/agent-akeout-hugging-face-model-delivers-a-ret-and-monero-miner-exclusively-to-agents/

## Corrections

None yet. JFrog cites the repository under its own identifier XRAY-1204820 and says its customers are protected against it. The post does not say whether Hugging Face has disabled the repository, so the status is unknown.
