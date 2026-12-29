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

GitHub gives 100 advisories a page, newest first. The collector reads page after page until one
reaches past the collection window, 14 days by default, and takes at most 100 pages for each
repository or package. Each request has its own time limit. A run that reaches the page limit with
the window still unread, or that loses a page, keeps what it read and reports a source failure.

## Grades

- **A**: a primary source (the advisory itself) and reproducible detail (a link to a commit or a
  pull request).
- **B**: a primary source without that detail, such as a vendor write up.
- **C**: a second-hand source. Records at C carry the warning line.

The collector does not grade D. An operator does that after reading the source.

## Ids and duplicates

A record id is the publication date, a hyphen, then the source URL as lowercase letters and
digits joined by hyphens. The same URL always gives the same id. A candidate is dropped when the
archive already holds its id, one of its source URLs, or one of its CVE or GHSA identifiers. A
malicious tool record is also dropped when the archive, or the same run, already holds the same
versions of the same package, so that GitHub and OpenSSF reporting one package give one record.

## Fields the source does not give

The schema has no "unknown" value for `poc` or `severity`. The collector sets `poc = false`
for advisories and OSV entries, where a proof of concept does not apply, and records that choice
on the candidate. For a malicious model the source rarely says whether a proof of concept
exists, so such a record is held. `real_harm` is always `unknown`. A candidate with no usable
severity, date or identifier is refused and counted, not guessed.

Categories come from keyword rules for runner advisories (`MT-RUNNER-*`) and from JFrog's own
published names for malicious models. A rule that fits nothing refuses the candidate.

A GitHub malware advisory becomes a malicious tool record (`MT-TOOL-MALICIOUS`) when it names
one package and one exact version. It also does when the package names itself an MCP server, an
agent skill or an agent plugin (its name or the summary holds `mcp`, `modelcontextprot` or
`skill`, or both `plugin` and `agent`) and the advisory gives several exact versions or every
version. Every other advisory stays a lead for a person.

## The private store

The public archive holds only what a visitor may see. Each new record's full summary, history and paid fields go to a private repository: `mti collect --private DIR` writes them there, and `tools/collect/private-store.sh` clones and pushes it with a fine grained token held in the `PRIVATE_STORE_TOKEN` secret, which needs read and write access to the contents of that repository and nothing else. Without the secret the run still collects and warns that the private halves were not stored. The push happens before any pull request opens, so a failed push stops the run and the next one collects again. Run the workflow by hand in `dry-run` mode to check the whole path without pushing or opening anything.

For a record that cites a GitHub advisory, the run reads the advisory and takes its score, weakness types and fix and release links. What the advisory doesn't give is left empty.

## Merge policy

Each record is judged on its own. A record merges automatically only when every condition holds:

1. The validator, the build check, the formatter, clippy, the tests and the infrastructure gate
   all pass in the job. The job runs them itself, because a pull request opened with the workflow
   token does not start the `ci.yml` checks.
2. The record is grade A or B, backed by a primary source.
3. No source disputes it, no existing record names the same repository, and every category is
   known to the taxonomy.
4. A malicious-model record is always held. The collector cannot tell from a source whether a
   model is a proof of concept, and it does not reproduce a model itself. A malicious model earns
   grade A only after the archive's static scanner reproduces it, and that step is a later one.
5. Its source answered in full. When a source fails, only the records from that source are held.
   A request that does not arrive, or is answered 429 or 5xx, is tried twice more, after 2 and 10
   seconds, with at most 20 repeated tries in a run.

A run opens up to two pull requests, and both carry record files only. The records that may merge
go into one, which the job merges as one squash commit, so a revert is one click. The held records
go into the other, which stays open with the `needs-operator` label, and each of them gets a ticket
(docs/tickets.md). The generated files are rebuilt on `dev` after a merge, by `calendar.yml`.

Each run starts by reading the open batches. A record held there is not written again while it is
still held. When nothing holds it any more, for instance because its source answers again, the run
writes it with the records that merge. A batch whose records are all on `dev` is closed.

Each batch is pushed to a branch of its own. If a push fails, the run fails with the reason and
keeps the batch as a patch in its `unpushed-batch` artifact, so no record is lost.
If a gate fails in the job, nothing is committed or merged. The run fails with the reason and keeps
what it wrote, with the gate report, in its `gate-failed-batch` artifact for 90 days.

## Unfinished runs

In the collect, recheck and closed repository jobs, each working step has a time limit, set so that
the job still has time to upload before its own limit. A run that fails or is cancelled for any other
reason keeps what it wrote and hadn't delivered, with its report, in the `unfinished-batch`,
`unfinished-recheck` or `unfinished-closed-state` artifact for 90 days.

## Recheck

The recheck pushes to a branch of its own for each run too. If the push fails, it keeps its changes
in the `unpushed-recheck` artifact. If a gate fails, it keeps them in `gate-failed-recheck`.

Each day the recheck checks one bucket of records. A record's bucket is its id's hash, taken
modulo seven, and the bucket is checked on the day whose number modulo seven is the same. Each
record is therefore checked about once a week. A removed record is checked on its day only once in
four weeks. The run report names the bucket and how many records it holds.

For each record, the recheck fetches every cited source. A source that does not answer 2xx is
listed in the report. Each Hugging Face repository is asked about:

- HTTP 200 sets the status to `live`.
- HTTP 404 sets the status to `removed`.
- HTTP 401 or 403 leaves the status `unknown` unless a read token is set in `HF_TOKEN`. Without a
  token, Hugging Face answers 401 for a missing repository as well as a private one, so the
  collector cannot tell them apart and does not guess.

The recheck asks one request a second. A 429 (rate limit) is retried once after a minute. A 429
that persists, or any 5xx answer, is reported as a source the recheck could not check, which is not
the same as a dead link. The recheck rewrites only the `status` and `status_checked` lines. It opens a pull request. When
only `status_checked` lines changed, the job merges it once its gates pass; a changed status is left for a person to
review.

## Failures

A source that fails does not stop the others. The run names each failure in its log and exits 3,
and the workflow then fails loudly after the records from the other sources are kept.

## Closed repositories

Some Hugging Face repositories cannot be tested while they stay closed: gated ones, disabled
ones, and ones that refuse the request with 401. The sandbox audit lists them in its tickets.
`mti recheck-closed` watches them on a schedule of their own, and a repository that opens is
handed to a scan step. A daily job in `.github/workflows/closed-recheck.yml` runs it and never runs a
scan. This repository is public, so the job names no repository anywhere: `tools/closed-recheck/run-private.sh`
keeps the state encrypted in `state/closed.enc` with the `STATE_KEY` secret, sends the collector's output to
a private file, and prints counts only. It opens no issues. A failed run keeps its log as the
`encrypted-run-log` artifact. To read the state or a log:

    STATE_KEY=... tools/closed-recheck/run-private.sh unseal state/closed.enc closed.json

The job needs the `HF_TOKEN` and `STATE_KEY` secrets. The systemd user units in `deploy/systemd/` are the
earlier home of the same run; the repository does not install them.
If `dev` moves during the run, the job fetches it, rebases and tries the push again, three times at
most. A state that still can't be pushed is kept in the `unpushed-closed-state` artifact.

### The state file

The state file has one entry for each closed repository: its id, why it was closed, the day it
was first found closed, how many checks it has had, the day of the last check, the day of the
next one, and its status. The file is kept sorted by id and written by an atomic rename, so an
interrupted run leaves the old file in place. Each entry also names the archive categories of its repository,
so a scan can record whether the archive's category was detected. A state file is
seeded once from the audit tickets. Each ticket names its repository and its categories:

    mti recheck-closed seed --tickets FILE --state FILE --on YYYY-MM-DD

Seeding refuses to overwrite a state file that already exists, and a ticket without a category list
is refused with its repository named.

The run reads and writes the state through a `RecheckState` trait: it asks which entries are due,
updates each one it checked, and commits the updates together. The JSON file is the only store
today. A database store follows when the entries pass 50,000 (matrix 126), and it will implement the
same trait, so the run does not change.

### The schedule

Each repository keeps its own schedule, counted from the day it was first found closed. It is
checked weekly for eight weeks, then twice two weeks apart, then once at each gap of three, four,
five weeks and so on, the gap widening by a week each time. There is no cap. A test checks
every gap in the sequence.

A check that runs late does not change the schedule. A repository that is overdue is checked on
the next run, and its next check is still counted from the first closed day.

### The probe

Each run asks about the repositories due on or before the run day, and no others. A probe reads
the repository's metadata from the Hub's model API, with the token from `HF_TOKEN`. The metadata
names the repository's files, and nothing is downloaded. The probe then makes one HEAD request for
the first file the metadata names. The answer is one of three things:

- Open: the metadata answers 2xx and the first file answers 2xx. The repository leaves the
  schedule and joins the opened list.
- Closed, with a reason the state file records as `last_reason`:
  - `refused`: the metadata answers 401 or 403.
  - `not_found`: the metadata answers 404, or the first file answers 404. A 404 is closed, not
    unknown, and the repository is never declared removed.
  - `no_files`: the metadata lists no files.
  - `gated`: the metadata lists a first file, and that file answers 401 or 403.
  A closed answer moves the schedule on, like any other.
- Unknown: a 429, a 5xx, a network failure, or metadata that cannot be read. The schedule does not
  move, and the repository is retried the next day. The run names each unknown answer in its
  output.

The run stops with an error if the token is not set, the state file cannot be read, or a file
cannot be written.

### The opened list and the hook

With `--opened FILE`, the run writes every repository found open that has not been scanned yet.
The file starts with the format line `mti-recheck-opened/1`, then the run day, then one object
for each repository with its id, its reason, its first closed day, the day it was found open and its
archive categories.

With `--on-opened PROGRAM`, the run also calls PROGRAM once for each repository still waiting for
its scan. The repository's id is the first argument, and its JSON object arrives on standard input.
The program inherits the environment, so it can read `HF_TOKEN` itself. Exit status 0 marks the
repository scanned, and it leaves the schedule. Any other status, or a run longer than six hours,
leaves the repository waiting. It is offered to the program again on the next run, and the run
exits 1 and names the failure in its output.

The scan itself is not part of the repository. Its program on the host downloads the repository
into the audit sandbox, scans it, records the result, closes the access ticket, and raises a
review ticket when nothing was detected. A scan counts as detected only when a rule mapped to one
of the repository's categories fires. A rule that fires for another category is recorded in
the result, but it does not count as a detection.
