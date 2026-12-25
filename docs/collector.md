# The collector

`mti collect` reads public sources, writes the records it does not hold yet, and rebuilds the
generated files. `mti recheck` checks the sources and model repositories that records cite.
The workflow `.github/workflows/collect.yml` runs both on a schedule.

## Sources

| Source | What it gives | Grade |
|---|---|---|
| GitHub security advisories, per repository (llama.cpp, vLLM, transformers, safetensors) and per package (pip transformers, vllm, gguf, safetensors; Go ollama) | Summary, identifiers, dates, severity, affected and patched versions | A with a commit or pull request link, otherwise B |
| OSV, for the same packages | Summary, identifiers, dates, severity | C, always second-hand |
| JFrog's blog feed | Posts about malicious models that name a Hugging Face repository and a JFrog category name | B |
| picklescan and fickling releases | Release notes that name an advisory | Reported as leads only; no category covers a scanner bypass yet |

The collector never copies an advisory's description, because it can hold exploit detail. It
uses the summary only.

## Grades

- **A**: a primary source (the advisory itself) and reproducible detail (a link to a commit or a
  pull request).
- **B**: a primary source without that detail, such as a vendor write up.
- **C**: a second-hand source. Records at C carry the warning line.

The collector does not grade D. An operator does that after reading the source.

## Ids and duplicates

A record id is the publication date, a hyphen, then the source URL as lowercase letters and
digits joined by hyphens. The same URL always gives the same id. A candidate is dropped when the
archive already holds its id, one of its source URLs, or one of its CVE or GHSA identifiers.

## Fields the source does not give

The schema has no "unknown" value for `poc` or `severity`. The collector sets `poc = false`
for advisories and OSV entries, where a proof of concept does not apply, and records that choice
on the candidate. For a malicious model the source rarely says whether a proof of concept
exists, so such a record is held. `real_harm` is always `unknown`. A candidate with no usable
severity, date or identifier is refused and counted, not guessed.

Categories come from keyword rules for runner advisories (`MT-RUNNER-*`) and from JFrog's own
published names for malicious models. A rule that fits nothing refuses the candidate.

## Merge policy (Q-949)

A batch of candidates merges automatically only when every condition holds:

1. The validator, the build check, the formatter, clippy, the tests and the infrastructure gate
   all pass in the job. The job runs them itself, because a pull request opened with the workflow
   token does not start the `ci.yml` checks.
2. Every record is grade A or B, backed by a primary source.
3. No source disputes a record, no existing record names the same repository, and every category
   is known to the taxonomy.
4. A malicious-model record is always held. The collector cannot tell from a source whether a
   model is a proof of concept, and it does not reproduce a model itself. A malicious model earns
   grade A only after the archive's static scanner reproduces it, and that step is a later one.
5. The pull request changes only `records/`, `dist/` and `README.md`.
6. Every source answered. A run with a failed source is held, so the batch is not merged on a
   partial picture.

A batch that fails any condition stays open with the `needs-operator` label, and each held record
gets a ticket (docs/tickets.md). A merged batch is one squash commit, so a revert is one click.

## Recheck

Each week the recheck fetches every cited source. A source that does not answer 2xx is listed in
the report. Each Hugging Face repository is asked about:

- HTTP 200 sets the status to `live`.
- HTTP 404 sets the status to `removed`.
- HTTP 401 or 403 leaves the status `unknown` unless a read token is set in `HF_TOKEN`. Without a
  token, Hugging Face answers 401 for a missing repository as well as a private one, so the
  collector cannot tell them apart and does not guess.

The recheck asks one request a second. A 429 (rate limit) is retried once after a minute. A 429
that persists, or any 5xx answer, is reported as a source the recheck could not check, which is not
the same as a dead link. The recheck rewrites only the `status` and `status_checked` lines. It opens a pull request for
review and never merges one.

## Failures

A source that fails does not stop the others. The run names each failure in its log and exits 3,
and the workflow then fails loudly after the records from the other sources are kept.
