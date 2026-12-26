# MITRE mapping

Each MT category in `taxonomy/categories.toml` names the MITRE techniques it maps to, in its `mitre_techniques` list. MITRE is the public catalogue of adversary techniques against AI systems. The mapping lets a reader find the archive's threats from the MITRE side, and it feeds the STIX export.

## The pinned release

| Item | Value |
|---|---|
| Source | The MITRE AI technique data repository on GitHub, the YAML file in its `dist` folder that holds the 5.6.0 release |
| Release | 5.6.0 |
| Commit | `779ecb9dfec0bf7f1642e64d6e68196a326c69c8` |
| Commit date | 2026-12-23 |
| Techniques | 170, including the sub techniques; tactics are not included |

The vendored copy is `taxonomy/mitre/techniques.toml`. It holds only the id and the name of each technique, with the pin recorded at its head. Every id and name in it matches the technique entries of the 5.6.0 file at the commit above.

The 5.6.0 file is marked as deprecated by the repository. Its current release is 2026.12, in the latest file of the same folder. Two of the ids the categories map to, `AML.T0018.002` and `AML.T0058`, are not in the 2026.12 release.

## Licence

The licence notice is `taxonomy/mitre/LICENSE`, copied verbatim from the mitre-data repository at the pinned commit. It is the Apache License 2.0 notice, copyright MITRE, and it points to the standard Apache 2.0 text. GitHub's licence detector reports the repository as having no detected licence, because the notice is a header and not the full text. The vendored file keeps the notice with the list it covers.

## Refreshing the pin

Vendor again from a new commit, update the pin fields in `techniques.toml`, then run the tests. The test `every_mapped_id_is_a_pinned_technique` fails if a category names an id that the new list does not have, so a mapping can never point at a technique that is not pinned.

## The mapping

| Category | MITRE techniques |
|---|---|
| MT-CUSTOM-OBJECT | AML.T0011.000 Unsafe AI Artifacts |
| MT-EMBEDDED-PAYLOAD | AML.T0018.002 Embed Malware |
| MT-EXEC-DESERIALISE | AML.T0011.000 Unsafe AI Artifacts; AML.T0010.003 AI Supply Chain Compromise: Model |
| MT-EXEC-INDIRECT | AML.T0011.000 Unsafe AI Artifacts; AML.T0010.003 AI Supply Chain Compromise: Model |
| MT-EXEC-NETWORK | AML.T0011.000 Unsafe AI Artifacts |
| MT-GRAPH-BACKDOOR | AML.T0018.001 Modify AI Model Architecture; AML.T0018.000 Poison AI Model |
| MT-GRAPH-OP | AML.T0011.000 Unsafe AI Artifacts |
| MT-LAYER-CODE | AML.T0011.000 Unsafe AI Artifacts |
| MT-LOADER-CODE | AML.T0010.001 AI Supply Chain Compromise: AI Software; AML.T0011.000 Unsafe AI Artifacts |
| MT-RESOURCE-EXHAUSTION | AML.T0029 Denial of AI Service |
| MT-RUNNER-EXEC | AML.T0049 Exploit Public-Facing Application |
| MT-RUNNER-MEMORY | AML.T0011.000 Unsafe AI Artifacts |
| MT-RUNNER-UPDATE | AML.T0010.001 AI Supply Chain Compromise: AI Software |
| MT-SUPPLY-COMPROMISED | AML.T0010.001 AI Supply Chain Compromise: AI Software; AML.T0010.003 AI Supply Chain Compromise: Model |
| MT-SUPPLY-NAMESPACE | AML.T0073 Impersonation |
| MT-SUPPLY-TYPOSQUAT | AML.T0011.001 User Execution: Malicious Package; AML.T0074 Masquerading |
| MT-TEMPLATE-EXEC | AML.T0011.000 Unsafe AI Artifacts; AML.T0058 Publish Poisoned Models |
| MT-TEMPLATE-INJECT | AML.T0058 Publish Poisoned Models; AML.T0018.000 Poison AI Model |

## Categories with no MITRE technique

These categories carry `mitre = []`. No MITRE technique describes them well enough, so none is forced.

- MT-ARCHIVE-TRAVERSAL: a path that escapes the folder is a file write, and MITRE has no technique for an archive path.
- MT-EVASION-MALFORMED: scanner evasion is not an MITRE technique, because Evade AI Model covers adversarial inputs to a model and not a file built to stop a scanner.
- MT-RUNNER-EXPOSURE: a runner that listens without a login is a configuration weakness, which MITRE does not describe as a technique.
- MT-SUSPICIOUS-STRINGS: code held as inert text does not run, so MITRE has no technique for it.

## The STIX export

`mti stix` writes `dist/stix.json`, a STIX 2.1 bundle. `mti stix --check` reports the file when it is out of date. `mti build` does not write it. The bundle holds three kinds of object:

- An `attack-pattern` for each technique in the pinned list. Its external reference names the source `mitre-aml` and the technique id.
- An `indicator` for each record whose indicators a STIX pattern can match: network addresses, domains, URLs and the file SHA-256. A record with only ports gets no indicator, because no pattern can match them. Its ports are kept in an `x_mti_ports` property on any indicator the record does have. Fuzzy hashes, fingerprints, template hashes and uploaders are not in the public archive, so they are not in the bundle.
- A `relationship` of type `indicates` from each indicator to each technique its categories map to, once per technique.

Defanged values are written refanged in the patterns, because a pattern matches only the real value. This is the one file where the archive writes a live form of an indicator. The records and `dist/feed.json` keep the defanged form. Object ids come from the kind and the key, and every timestamp comes from a record or the pin, so the same archive always gives the same bytes.
