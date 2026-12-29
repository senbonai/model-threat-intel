# MITRE mapping

Each MT category in `taxonomy/categories.toml` names the MITRE techniques it maps to, in its `mitre_techniques` list. MITRE is the public catalogue of adversary techniques against AI systems. The mapping lets a reader find the archive's threats from the MITRE side, and it feeds the STIX export.

## The pinned release

| Item | Value |
|---|---|
| Source | The MITRE AI technique data repository on GitHub, the YAML file in its `dist` folder that holds the 2026.12 release |
| Release | 2026.12 |
| Commit | `779ecb9dfec0bf7f1642e64d6e68196a326c69c8` |
| Commit date | 2026-12-23 |
| Techniques | 240, including the sub techniques; tactics are not included |

The vendored copy is `taxonomy/mitre/techniques.toml`. It holds only the id and the name of each technique, with the pin recorded at its head. Every id and name in it matches the technique entries of the 2026.12 file at the commit above.

The pin moved from release 5.6.0. The repository marks 5.6.0 as deprecated, and three categories mapped to techniques that 2026.12 no longer has. Those three are remapped below.

## Licence

The licence notice is `taxonomy/mitre/LICENSE`, copied verbatim from the MITRE technique data repository at the pinned commit. It is the Apache License 2.0 notice, copyright MITRE, and it points to the standard Apache 2.0 text. GitHub's licence detector reports the repository as having no detected licence, because the notice is a header and not the full text. The vendored file keeps the notice with the list it covers.

## Refreshing the pin

Vendor again from a new commit, update the pin fields in `techniques.toml`, then run the tests. The test `every_mapped_id_is_a_pinned_technique` fails if a category names an id that the new list does not have, so a mapping can never point at a technique that is not pinned.

## The mapping

The table lists every category that maps to at least one technique, with the names in the pinned release. A sub technique is written as its parent, a colon, then its own name.

| Category | MITRE techniques |
|---|---|
| MT-EXEC-DESERIALISE | AML.T0011.000 User Execution: Unsafe AI Artifacts; AML.T0010.003 Supply Chain Compromise: Model Repository |
| MT-EXEC-INDIRECT | AML.T0011.000 User Execution: Unsafe AI Artifacts; AML.T0010.003 Supply Chain Compromise: Model Repository |
| MT-EXEC-NETWORK | AML.T0011.000 User Execution: Unsafe AI Artifacts |
| MT-LAYER-CODE | AML.T0011.000 User Execution: Unsafe AI Artifacts |
| MT-CUSTOM-OBJECT | AML.T0011.000 User Execution: Unsafe AI Artifacts |
| MT-GRAPH-OP | AML.T0011.000 User Execution: Unsafe AI Artifacts |
| MT-EMBEDDED-PAYLOAD | AML.T0148 Embed Malicious Code in AI Artifacts |
| MT-RESOURCE-EXHAUSTION | AML.T0029 Denial of AI Service |
| MT-GRAPH-BACKDOOR | AML.T0018.001 Manipulate AI Model Artifact: Modify AI Model Architecture; AML.T0018.000 Manipulate AI Model Artifact: Modify AI Model Weights |
| MT-TEMPLATE-EXEC | AML.T0011.000 User Execution: Unsafe AI Artifacts; AML.T0115.001 Publish Poisoned AI Artifacts: Models |
| MT-TEMPLATE-INJECT | AML.T0115.001 Publish Poisoned AI Artifacts: Models; AML.T0018.000 Manipulate AI Model Artifact: Modify AI Model Weights |
| MT-LOADER-CODE | AML.T0010.001 Supply Chain Compromise: Software; AML.T0011.000 User Execution: Unsafe AI Artifacts |
| MT-RUNNER-MEMORY | AML.T0011.000 User Execution: Unsafe AI Artifacts |
| MT-RUNNER-EXEC | AML.T0049 Exploit Public-Facing Application |
| MT-RUNNER-UPDATE | AML.T0010.001 Supply Chain Compromise: Software |
| MT-SUPPLY-COMPROMISED | AML.T0010.001 Supply Chain Compromise: Software; AML.T0010.003 Supply Chain Compromise: Model Repository |
| MT-SUPPLY-TYPOSQUAT | AML.T0011.001 User Execution: Malicious Package; AML.T0074 Masquerading |
| MT-SUPPLY-NAMESPACE | AML.T0073 Impersonation |
| MT-SKILL-EXEC | AML.T0010.005 Supply Chain Compromise: AI Agent Tool |
| MT-SKILL-INJECT | AML.T0051 LLM Prompt Injection |
| MT-MCP-POISON | AML.T0010.005 Supply Chain Compromise: AI Agent Tool |
| MT-MCP-RUGPULL | AML.T0010.005 Supply Chain Compromise: AI Agent Tool |
| MT-WEIGHT-BACKDOOR | AML.T0018.000 Manipulate AI Model Artifact: Modify AI Model Weights |
| MT-TOOL-MALICIOUS | AML.T0010.005 Supply Chain Compromise: AI Agent Tool |

## Remapped categories

Three categories named techniques that the 2026.12 release no longer has. Each moved to the nearest technique the release still carries.

- MT-EMBEDDED-PAYLOAD: `AML.T0018.002` Embed Malware was removed. It is replaced by `AML.T0148` Embed Malicious Code in AI Artifacts, which describes a payload carried inside an AI artifact and run when the artifact is loaded or deserialised. That is the behaviour the category describes, and the new name says it in the same terms.
- MT-TEMPLATE-EXEC and MT-TEMPLATE-INJECT: `AML.T0058` Publish Poisoned Models was removed. It is replaced by `AML.T0115.001` Publish Poisoned AI Artifacts: Models, which describes publishing a poisoned model through a registry, a repository or another distribution channel. Both categories are chat templates that ride in a model file published on a hub, so publishing a model is the nearest technique. The parent technique covers every kind of artifact, so the sub technique is the closer fit.

## Categories with no MITRE technique

These categories carry `mitre = []`. No MITRE technique describes them well enough, so none is forced.

- MT-ARCHIVE-TRAVERSAL: a path that escapes the folder is a file write, and MITRE has no technique for an archive path.
- MT-EVASION-MALFORMED: scanner evasion is not an MITRE technique, because Evade AI Model covers adversarial inputs to a model and not a file built to stop a scanner.
- MT-RUNNER-EXPOSURE: a runner that listens without a login is a configuration weakness, which MITRE does not describe as a technique.
- MT-SUSPICIOUS-STRINGS: code held as inert text does not run, so MITRE has no technique for it.

## The STIX export

`mti build` writes `dist/stix.json`, a STIX 2.1 bundle, and `mti build --check` reports it when it is out of date. `mti stix` writes or checks that file alone. The bundle holds three kinds of object:

- An `attack-pattern` for each technique in the pinned list. Its external reference names the source `mitre-aml` and the technique id.
- An `indicator` for each record that names a repository or a file SHA-256. A Hugging Face repository is matched by the address of its page and of anything below it, a subject on any other hub by its name as a `software` object, and a file by its hash. The clauses are joined with `OR`. The network indicators of a record (addresses, domains, URLs and ports) are not exported.
- A `relationship` of type `indicates` from each indicator to each technique its categories map to, once per technique.

An indicator has the type `malicious-activity`. A disputed record stays in the bundle, and its indicator is marked in three fields so a consumer can filter it out:

- `confidence` is `15`, which is "Low" (1 to 29) on the None, Low, Med and High scale in appendix A of STIX 2.1;
- `labels` holds `disputed` and `unverified`;
- `indicator_types` is `anomalous-activity` instead of `malicious-activity`.

An indicator of a record that is not disputed has no `confidence`.

Every indicator also carries the record's title, its categories, severity and status as `labels` (with `proof-of-concept` where it applies), and its sources and record page as `external_references`. It does not carry the summary.

A withdrawn record also stays in the bundle, so that a consumer who already holds its indicator learns of the withdrawal. Its indicator has `revoked` set to `true` and the type `anomalous-activity`, never `malicious-activity`, and its `modified` date moves to the withdrawal date.

The records and the files in `dist/feed/` keep the defanged form of every value. Object ids come from the kind and the key, and every timestamp comes from a record or the pin, so the same archive always gives the same bytes.
