+++
id = "2026-10-27-security-finder-flax-rce-poc"
kind = "malicious-model"
title = "Research proof of concept on Hugging Face: security-finder/flax-rce-poc"
date = 2026-10-27
date_precision = "day"
disclosed = 2026-10-27
added = 2026-12-25
category = ["MT-TEMPLATE-EXEC"]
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
repo = "security-finder/flax-rce-poc"
revision = ""
files = []

[[sources]]
url = "https://huggingface.co/security-finder/flax-rce-poc"
publisher = "Hugging Face"
published = 2026-10-27
primary = true
+++

## Summary
A GGUF model file whose chat template contains the attribute chain used to escape a Jinja2 sandbox. Rendered in two tests in a sandbox with no network, the template reaches the base object's subclasses in an unsandboxed Jinja2 environment and starts a process once the process module is loaded. Jinja2's sandboxed environment blocks the same template. A loader that renders this template without that sandbox can run code on the host.

## Sources

- Hugging Face, 2026-10-27: https://huggingface.co/security-finder/flax-rce-poc

## Corrections

Imported from the shipped malicious model list (schema /3, version 4). The category was first assigned automatically from the record name. Reviewed on 2026-12-26 (file review, Q-958): The file review found no code path in the file, so this record may not describe a threat.

Corrected on 2026-12-26 (Q-1073 and Q-1080): the description as a serialised Flax model is wrong, and the earlier file review note above is superseded. The file poc_flax.msgpack is a 297 byte GGUF file with no tensors and three metadata keys. Its chat template carries the attribute chain of a Jinja2 sandbox escape. The category changes from MT-EXEC-DESERIALISE to MT-TEMPLATE-EXEC, because the risk sits in the template and not in a serialised object. The record is marked disputed: one reviewer read the file as plain msgpack and missed the GGUF format, while a second reviewer read the GGUF structure. The template was not rendered, so exploitability is not confirmed.

Rated high on 2026-12-26 (Q-1088): Senbonzakura's own assessment, not an independent finding. The template is dangerous where a chat template is rendered without a sandbox, which happens in practice. The review read the file's structure and did not render the template, so the escape is unconfirmed.

Corrected on 2026-12-26 (Q-1089 and Q-1090): the template was rendered in a throwaway sandbox with no network, first with the standard Jinja2 environment and then with its sandboxed environment. The escape reaches the base object's subclasses in an unsandboxed environment, so the attack path is live. Whether it starts a process depends on the host: with the process module not loaded, the render returned an empty string and started nothing. With the process module loaded first, as a typical serving app would have it, the render did start a shell, which tried to run a command that does not exist on Linux and failed. The sandboxed Jinja2 environment blocks the same template with a security error. The record stays disputed, because a real payload would run wherever the process module is loaded and the render is unsandboxed.

Corrected on 2026-12-26 (follow-up to the Q-1089 and Q-1090 renders): the summary now states the render results. The disputed flag and the warning under the summary are removed, because the dispute was over whether the template was dangerous and both renders settled that. The severity was first set to high, and it is now critical. Senbonzakura rates it critical on its own research: after two renders in a sandbox with no network (Q-1089 and Q-1090), the template was shown to start a process when rendered without a sandbox.
