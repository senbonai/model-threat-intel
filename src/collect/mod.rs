//! The collector: reads public sources, grades what it finds, drops what the
//! archive already holds, writes the rest as record files, and says what a
//! person still has to decide. It never merges anything itself; the workflow
//! merges a day's batch only when the policy in `policy` allows it.

pub mod candidate;
pub mod clawhub_scan;
pub mod closed;
pub mod closed_state;
pub mod feed;
pub mod fetch;
pub mod gated_feed;
pub mod github;
pub mod ossf;
pub mod osv;
pub mod policy;
pub mod private_half;
pub mod recheck;
pub mod releases;
pub mod schedule;
pub mod source;
pub mod syndication;
pub mod vulnerable_mcp;
pub mod withdrawal;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, Value};

use crate::build;
use crate::date::Date;
use crate::record::{self, Affected, Record, Subject};
use crate::taxonomy::Taxonomy;
use crate::validate;
use candidate::{id_for, Candidate, Published, MALICIOUS, TOOL};
use fetch::Fetch;
use policy::Decision;
use source::Quarantine;

/// Why a source item was not turned into a candidate, counted by reason.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Skips {
    pub counts: BTreeMap<String, usize>,
}

impl Skips {
    pub const WITHDRAWN: &'static str = "withdrawn at the source";
    pub const NO_DATE: &'static str = "the source gives no usable date";
    pub const OLDER: &'static str = "older than the collection window";
    pub const NO_SEVERITY: &'static str = "the source gives no usable severity";
    pub const NO_PRODUCT: &'static str = "no affected product is named";
    pub const NO_CATEGORY: &'static str = "no category fits the text";
    pub const NO_IDENTIFIER: &'static str = "no CVE or GHSA identifier";
    pub const MALICIOUS_PACKAGE: &'static str = "a malicious-package record (another source)";
    pub const NOT_A_MODEL_THREAT: &'static str = "not about a malicious model";
    pub const NO_MODEL_REPO: &'static str = "names no Hugging Face model repository";
    pub const NO_ADVISORY: &'static str = "the release names no advisory";
    pub const ALREADY_IN_ARCHIVE: &'static str = "already in the archive";
    pub const INVALID: &'static str = "does not pass validation";
    pub const CLEAN_VERDICT: &'static str = "the source's scan verdict is clean";
    pub const NOT_YET_SCANNED: &'static str = "ClawHub has not finished scanning the skill";
    pub const SCAN_FAILED: &'static str = "ClawHub could not scan the skill, so it has no verdict";
    pub const NOT_AGENT_RELATED: &'static str =
        "no agent, skill or model word in the name or summary";

    pub fn add(&mut self, reason: &str) {
        *self.counts.entry(reason.to_string()).or_insert(0) += 1;
    }

    pub fn total(&self) -> usize {
        self.counts.values().sum()
    }
}

/// The wait between requests to the OpenSSF repository, so the reads stay polite.
const OSSF_PAUSE: std::time::Duration = std::time::Duration::from_millis(100);

/// What one source gave back: its candidates, its refusals, and its failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRun {
    pub name: String,
    pub fetched: usize,
    pub found: Vec<Candidate>,
    pub skips: Skips,
    pub errors: Vec<String>,
    pub leads: Vec<String>,
    /// Set when the source's format drifted; its items were then left out.
    pub quarantine: Option<Quarantine>,
    /// Advisories the source withdrew, to mirror into existing records.
    pub withdrawals: Vec<source::Withdrawal>,
}

impl SourceRun {
    pub fn new(name: &str) -> SourceRun {
        SourceRun {
            name: name.to_string(),
            fetched: 0,
            found: Vec::new(),
            skips: Skips::default(),
            errors: Vec::new(),
            leads: Vec::new(),
            quarantine: None,
            withdrawals: Vec::new(),
        }
    }
}

/// What the archive already holds, so the collector does not write it twice.
#[derive(Debug, Default)]
pub struct Known {
    ids: BTreeSet<String>,
    urls: BTreeSet<String>,
    advisories: BTreeSet<String>,
    repos: BTreeSet<String>,
    /// Malicious tool packages with their versions, which two publishers name under different ids.
    packages: BTreeSet<String>,
}

/// One key for each package of a malicious tool, with its versions in order.
fn package_keys(categories: &[String], subjects: &[Subject], affected: &[Affected]) -> Vec<String> {
    if !categories.iter().any(|category| category == TOOL) {
        return Vec::new();
    }
    let mut keys = Vec::new();
    for subject in subjects {
        for entry in affected.iter().filter(|a| a.product == subject.repo) {
            let mut versions: Vec<&str> = entry.versions.split(", ").collect();
            versions.sort_unstable();
            keys.push(format!(
                "{}/{}@{}",
                subject.hub,
                subject.repo,
                versions.join(", ")
            ));
        }
    }
    keys
}

fn normal_url(url: &str) -> String {
    url.trim_end_matches('/').to_ascii_lowercase()
}

impl Known {
    pub fn from_records(records: &[Record]) -> Known {
        let mut known = Known::default();
        for record in records {
            known.ids.insert(record.id.clone());
            known.ids.extend(record.aliases.iter().cloned());
            for source in &record.sources {
                known.urls.insert(normal_url(&source.url));
            }
            for affected in &record.affected {
                known.advisories.extend(affected.ids.iter().cloned());
            }
            known.packages.extend(package_keys(
                &record.categories,
                &record.subjects,
                &record.affected,
            ));
            for subject in &record.subjects {
                known
                    .repos
                    .insert(format!("{}/{}", subject.hub, subject.repo));
            }
        }
        known
    }

    /// Same record, source or advisory, or the same versions of the same malicious package.
    fn is_duplicate(&self, c: &Candidate) -> bool {
        self.ids.contains(&id_for(c.date, &c.url))
            || self.urls.contains(&normal_url(&c.url))
            || c.advisory_ids.iter().any(|id| self.advisories.contains(id))
            || package_keys(&c.categories, &c.subjects, &c.affected)
                .iter()
                .any(|key| self.packages.contains(key))
    }

    fn repo_key(c: &Candidate) -> Option<String> {
        c.subjects.first().map(|s| format!("{}/{}", s.hub, s.repo))
    }

    /// Whether the candidate names a model repository the archive already has.
    fn names_known_repo(&self, c: &Candidate) -> bool {
        Known::repo_key(c).is_some_and(|key| self.repos.contains(&key))
    }

    fn remember(&mut self, c: &Candidate) {
        self.packages
            .extend(package_keys(&c.categories, &c.subjects, &c.affected));
        self.ids.insert(id_for(c.date, &c.url));
        self.urls.insert(normal_url(&c.url));
        self.advisories.extend(c.advisory_ids.iter().cloned());
        if let Some(key) = Known::repo_key(c) {
            self.repos.insert(key);
        }
    }
}

/// A candidate on its way into the archive: whether another record names its repository, and why
/// it is held (empty when it may merge).
type Accepted = (Candidate, bool, Vec<String>);

/// The inputs of one run.
pub struct Options {
    pub root: PathBuf,
    pub since: Date,
    pub today: Date,
    pub github_token: Option<String>,
    pub tickets: Option<PathBuf>,
    /// The slug file the closed threatwatch wrote; when set, the ClawHub scan verdicts run over it.
    pub clawhub_slugs: Option<PathBuf>,
    /// A folder whose `records/` holds what the open batches hold. A candidate found there that is
    /// still held is not written again; one that may now merge is written.
    pub held: Option<PathBuf>,
    /// A checkout of the private store, where each new record's private half is written.
    pub private: Option<PathBuf>,
}

/// What the open batches already hold.
fn held_records(options: &Options, taxonomy: &Taxonomy) -> Result<Known, String> {
    let Some(dir) = &options.held else {
        return Ok(Known::default());
    };
    let loaded = validate::load(dir, taxonomy)?;
    if let Some(first) = loaded.problems.first() {
        return Err(format!(
            "a record in an open batch does not validate: {first}"
        ));
    }
    Ok(Known::from_records(&loaded.records))
}

/// The printed result: text for the log, and the exit code.
#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub text: String,
    /// 0 when every source answered, 3 when some did not (the records written are still kept).
    pub code: i32,
}

/// Loads the archive, which must be clean before anything is collected.
pub fn load_archive(root: &Path) -> Result<(Taxonomy, validate::Loaded), String> {
    let taxonomy = Taxonomy::load(&root.join("taxonomy/categories.toml"))?;
    let loaded = validate::load(root, &taxonomy)?;
    if let Some(first) = loaded.problems.first() {
        return Err(format!(
            "the archive has {} problems, so nothing is collected. First: {first}. Run mti validate.",
            loaded.problems.len()
        ));
    }
    Ok((taxonomy, loaded))
}

/// One collection run: every source, then the write, the rebuild and the tickets.
/// The ClawHub scan verdicts, when a slug file was given. A slug file that cannot be read is a failed
/// source with its plain reason, never a silent skip; without a slug file the source does not run.
fn clawhub_run(fetch: &dyn Fetch, options: &Options) -> Option<SourceRun> {
    let path = options.clawhub_slugs.as_deref()?;
    Some(match clawhub_scan::read_slug_file(path) {
        Ok(slugs) => clawhub_scan::collect(fetch, &slugs, options.since),
        Err(reason) => {
            let mut failed = SourceRun::new("ClawHub scan verdicts");
            failed.errors.push(reason);
            failed
        }
    })
}

pub fn run(fetch: &dyn Fetch, options: &Options) -> Result<Report, String> {
    let (taxonomy, loaded) = load_archive(&options.root)?;
    let mut known = Known::from_records(&loaded.records);
    let token = options.github_token.as_deref();
    let mut runs = vec![
        github::collect(fetch, token, options.since),
        osv::collect(fetch, options.since),
        feed::collect(fetch, options.since, &taxonomy),
        releases::collect(fetch, options.since),
        ossf::collect(fetch, token, OSSF_PAUSE, options.since),
        gated_feed::collect(gated_feed::SNYK, fetch, options.since),
        gated_feed::collect(gated_feed::UNIT42, fetch, options.since),
        gated_feed::collect(gated_feed::SOCKET, fetch, options.since),
        vulnerable_mcp::collect(fetch, options.since),
    ];
    runs.extend(clawhub_run(fetch, options));

    let held = held_records(options, &taxonomy)?;
    let mut duplicates = 0usize;
    let mut still_held = 0usize;
    let mut accepted: Vec<Accepted> = Vec::new();
    for source in &runs {
        for c in &source.found {
            if known.is_duplicate(c) {
                duplicates += 1;
                continue;
            }
            let repo_conflict = known.names_known_repo(c);
            let mut reasons = match policy::decide(c, &taxonomy, repo_conflict) {
                Decision::Merge => Vec::new(),
                Decision::Hold(reasons) => reasons,
            };
            if !source.errors.is_empty() {
                reasons.push(policy::SOURCE_FAILED.to_string());
            }
            if !reasons.is_empty() && held.is_duplicate(c) {
                still_held += 1;
                continue;
            }
            known.remember(c);
            accepted.push((c.clone(), repo_conflict, reasons));
        }
    }

    let mut invalid: Vec<(String, String)> = Vec::new();
    let mut written: Vec<(String, Accepted)> = Vec::new();
    let mut taken: BTreeSet<String> = loaded.records.iter().map(|r| r.id.clone()).collect();
    let mut unread: Vec<(String, String)> = Vec::new();
    let mut stored = 0usize;
    for (c, conflict, reasons) in accepted {
        let folder = c.date.month_folder();
        let advisories = private_half::read_advisory(fetch, token, &c).unwrap_or_else(|reason| {
            unread.push((c.url.clone(), reason));
            BTreeMap::new()
        });
        let published = c.publish(&taken, options.today, advisories);
        let Published {
            id,
            public: text,
            private,
        } = match published {
            Ok(found) => found,
            Err(reason) => {
                invalid.push((id_for(c.date, &c.url), reason));
                continue;
            }
        };
        let reason = match record::parse(&text) {
            Ok(rec) => validate::check(&rec, &id, &folder, &taxonomy, &text)
                .into_iter()
                .next(),
            Err(reason) => Some(reason),
        };
        if let Some(reason) = reason {
            invalid.push((id, reason));
            continue;
        }
        let dir = options.root.join("records").join(&folder);
        fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        let path = dir.join(format!("{id}.md"));
        fs::write(&path, &text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        if let Some(store) = &options.private {
            private_half::write(store, c.date, &id, &private)?;
            stored += 1;
        }
        taken.insert(id.clone());
        written.push((id, (c, conflict, reasons)));
    }

    let corrected = withdrawal_corrections(&options.root, &loaded.records, &taxonomy, &runs)?;
    let reloaded = validate::load(&options.root, &taxonomy)?;
    if let Some(first) = reloaded.problems.first() {
        return Err(format!("the written records do not validate: {first}"));
    }
    let readme_path = options.root.join("README.md");
    let readme = fs::read_to_string(&readme_path)
        .map_err(|e| format!("cannot read {}: {e}", readme_path.display()))?;
    let files = build::render(&reloaded.records, &taxonomy, &readme, options.today)?;
    let (generated, _) = build::write_archive(&options.root, &files)?;

    let tickets: Vec<Value> = written
        .iter()
        .filter(|(_, (_, _, reasons))| !reasons.is_empty())
        .map(|(id, (c, conflict, reasons))| {
            let mut ticket = policy::ticket(c, reasons, *conflict);
            ticket["record_id"] = json!(id);
            ticket
        })
        .collect();
    // Records with no ticket merge, and so do the corrections to records already there.
    let auto_merge = written.len() > tickets.len() || !corrected.is_empty();
    let drift = drift_tickets(&runs);
    let quarantined = drift.len();
    let document = json!({
        "format": "mti-ticket/1",
        "run_date": options.today.to_string(),
        "since": options.since.to_string(),
        "auto_merge": auto_merge,
        "pull_request": Value::Null,
        "records": written.iter().map(|(id, _)| id).collect::<Vec<_>>(),
        "tickets": tickets,
        "drift": drift,
    });
    let tickets_text = tickets_json(&document)?;
    if let Some(path) = &options.tickets {
        fs::write(path, format!("{tickets_text}\n"))
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }

    let failed: usize = runs.iter().map(|r| r.errors.len()).sum::<usize>() + quarantined;
    let mut text = summary(
        options,
        &runs,
        duplicates,
        still_held,
        &written,
        &invalid,
        generated,
        &document,
        &tickets_text,
        failed,
        corrected.len(),
    );
    if options.private.is_some() {
        text.push_str(&format!("\nprivate halves written: {stored}"));
    }
    for (url, reason) in &unread {
        text.push_str(&format!("\nadvisory not read for {url}: {reason}"));
    }
    Ok(Report {
        text,
        code: if failed > 0 { 3 } else { 0 },
    })
}

/// One drift ticket per quarantined source: the source, the first failing field and the reason.
fn drift_tickets(runs: &[SourceRun]) -> Vec<Value> {
    runs.iter()
        .filter_map(|run| run.quarantine.as_ref().map(|q| (run, q)))
        .map(|(run, q)| {
            json!({
                "kind": "drift",
                "source": q.source,
                "name": run.name,
                "field": q.field,
                "reason": q.reason,
                "severity": "high",
                "status": "needs-operator",
            })
        })
        .collect()
}

/// The tickets document as indented JSON, or the reason it cannot be written.
fn tickets_json<T: Serialize>(document: &T) -> Result<String, String> {
    serde_json::to_string_pretty(document).map_err(|e| format!("cannot write the tickets: {e}"))
}

#[allow(clippy::too_many_arguments)]
fn summary(
    options: &Options,
    runs: &[SourceRun],
    duplicates: usize,
    still_held: usize,
    written: &[(String, Accepted)],
    invalid: &[(String, String)],
    generated: usize,
    document: &Value,
    tickets_text: &str,
    failed: usize,
    corrected: usize,
) -> String {
    let mut lines = vec![format!(
        "collect: window from {}, checked {}",
        options.since, options.today
    )];
    for run in runs {
        lines.push(format!(
            "{}: fetched {}, {} candidates, {} refused, {} leads",
            run.name,
            run.fetched,
            run.found.len(),
            run.skips.total(),
            run.leads.len()
        ));
        for (reason, count) in &run.skips.counts {
            lines.push(format!("  refused {count}: {reason}"));
        }
        for lead in &run.leads {
            lines.push(format!("  lead: {lead}"));
        }
        for error in &run.errors {
            lines.push(format!("  FAILED: {error}"));
        }
        if let Some(q) = &run.quarantine {
            lines.push(format!(
                "  QUARANTINED {} (field {}): {}",
                q.source, q.field, q.reason
            ));
        }
    }
    lines.push(format!("already in the archive: {duplicates}"));
    lines.push(format!("already held in an open batch: {still_held}"));
    lines.push(format!(
        "withdrawn advisories: {corrected} records corrected"
    ));
    for (id, reason) in invalid {
        lines.push(format!("refused {}: {id}: {reason}", Skips::INVALID));
    }
    lines.push(format!(
        "written: {} records, {} generated files refreshed",
        written.len(),
        generated
    ));
    for (id, (c, _, _)) in written {
        lines.push(format!("  {} ({}, grade {})", id, c.kind, c.confidence));
    }
    let held = document["tickets"].as_array().map(Vec::len).unwrap_or(0);
    lines.push(format!(
        "auto merge: {} ({} held for an operator)",
        document["auto_merge"], held
    ));
    if failed > 0 {
        lines.push(format!("{failed} source failure(s); the exit code is 3"));
    }
    lines.push("ticket summary:".into());
    lines.push(tickets_text.to_string());
    lines.join("\n")
}

/// Mirrors each withdrawal into the existing records that name its advisory and
/// returns the ids of the records changed. A record already withdrawn is left as it is.
fn withdrawal_corrections(
    root: &Path,
    records: &[Record],
    taxonomy: &Taxonomy,
    runs: &[SourceRun],
) -> Result<Vec<String>, String> {
    let mut holders: BTreeMap<&str, &Record> = BTreeMap::new();
    for record in records {
        for affected in &record.affected {
            for id in &affected.ids {
                holders.entry(id.as_str()).or_insert(record);
            }
        }
    }
    let mut changed = Vec::new();
    for run in runs {
        for withdrawal in &run.withdrawals {
            let Some(&record) = holders.get(withdrawal.advisory_id.as_str()) else {
                continue;
            };
            let folder = record.date.month_folder();
            let path = root
                .join("records")
                .join(&folder)
                .join(format!("{}.md", record.id));
            let text = fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            let reason = format!(
                "{} withdrew advisory {} on {}",
                withdrawal.publisher, withdrawal.advisory_id, withdrawal.withdrawn_on
            );
            let applied = withdrawal::withdraw_text(&text, withdrawal.withdrawn_on, &reason)
                .map_err(|e| format!("cannot withdraw {}: {e}", record.id))?;
            let Some(new_text) = applied else {
                continue;
            };
            let parsed = record::parse(&new_text)
                .map_err(|e| format!("the withdrawn {} does not parse: {e}", record.id))?;
            if let Some(problem) =
                validate::check(&parsed, &record.id, &folder, taxonomy, &new_text)
                    .into_iter()
                    .next()
            {
                return Err(format!(
                    "the withdrawal of {} would not validate: {problem}",
                    record.id
                ));
            }
            fs::write(&path, &new_text)
                .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
            changed.push(record.id.clone());
        }
    }
    Ok(changed)
}

/// Counts of candidates by kind, for tests and logs.
pub fn by_kind(candidates: &[Candidate]) -> BTreeMap<&'static str, usize> {
    let mut counts = BTreeMap::new();
    for c in candidates {
        *counts.entry(c.kind).or_insert(0) += 1;
    }
    counts
}

/// Whether a candidate is a malicious-model record.
pub fn is_malicious(c: &Candidate) -> bool {
    c.kind == MALICIOUS
}

#[cfg(test)]
mod tests {
    use super::fetch::canned::Canned;
    use super::*;

    fn archive(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mti-collect-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("taxonomy")).unwrap();
        fs::create_dir_all(dir.join("records")).unwrap();
        fs::copy(
            concat!(env!("CARGO_MANIFEST_DIR"), "/taxonomy/categories.toml"),
            dir.join("taxonomy/categories.toml"),
        )
        .unwrap();
        fs::write(
            dir.join("README.md"),
            "# Archive\n\n<!-- BEGIN:generated -->\nold\n<!-- END:generated -->\n",
        )
        .unwrap();
        dir
    }

    fn options(root: &Path, tickets: Option<PathBuf>) -> Options {
        Options {
            root: root.to_path_buf(),
            since: Date::parse("2000-01-01").unwrap(),
            today: Date::parse("2026-12-25").unwrap(),
            github_token: None,
            tickets,
            clawhub_slugs: None,
            held: None,
            private: None,
        }
    }

    const OSSF_FOLDERS: &str = r#"[{"name":"npm","type":"dir"},{"name":"pypi","type":"dir"}]"#;

    fn full_fixtures() -> Canned {
        fixtures_with(include_str!(
            "../../tests/fixtures/collect/gh-llama-repo.json"
        ))
    }

    /// The full fixture set, with the llama repository answer given by the caller.
    fn fixtures_with(llama: &str) -> Canned {
        let transformers = include_str!("../../tests/fixtures/collect/gh-transformers-pip.json");
        let ollama = include_str!("../../tests/fixtures/collect/gh-ollama-go.json");
        let vllm = include_str!("../../tests/fixtures/collect/gh-vllm-pip.json");
        let osv_t = include_str!("../../tests/fixtures/collect/osv-transformers.json");
        let feed = include_str!("../../tests/fixtures/collect/jfrog-feed.xml");
        let pick = include_str!("../../tests/fixtures/collect/picklescan-releases.json");
        let fick = include_str!("../../tests/fixtures/collect/fickling-releases.json");
        Canned::new(vec![
            (
                "https://api.github.com/repos/ggml-org/llama.cpp/",
                200,
                llama,
            ),
            ("https://api.github.com/repos/vllm-project/vllm/", 200, "[]"),
            ("https://api.github.com/repos/huggingface/", 200, "[]"),
            (
                "https://api.github.com/advisories?ecosystem=pip&affects=transformers",
                200,
                transformers,
            ),
            (
                "https://api.github.com/advisories?ecosystem=pip&affects=vllm",
                200,
                vllm,
            ),
            (
                "https://api.github.com/advisories?ecosystem=pip&affects=gguf",
                200,
                "[]",
            ),
            (
                "https://api.github.com/advisories?ecosystem=pip&affects=safetensors",
                200,
                "[]",
            ),
            (
                "https://api.github.com/advisories?ecosystem=go",
                200,
                ollama,
            ),
            (
                "https://api.github.com/advisories?type=malware&ecosystem=npm",
                200,
                "[]",
            ),
            (
                "https://api.github.com/advisories?type=malware&ecosystem=pip",
                200,
                "[]",
            ),
            (
                "https://api.github.com/repos/ossf/malicious-packages/contents/osv/malicious",
                200,
                OSSF_FOLDERS,
            ),
            (
                "https://api.github.com/repos/ossf/malicious-packages/commits?",
                200,
                "[]",
            ),
            (
                gated_feed::SNYK.url,
                200,
                include_str!("../../tests/fixtures/sources/snyk-feed.xml"),
            ),
            (
                gated_feed::UNIT42.url,
                200,
                include_str!("../../tests/fixtures/sources/unit42-feed.xml"),
            ),
            (
                gated_feed::SOCKET.url,
                200,
                include_str!("../../tests/fixtures/sources/socket-feed.xml"),
            ),
            (
                vulnerable_mcp::URL,
                200,
                include_str!("../../tests/fixtures/sources/vulnerable-mcp.html"),
            ),
            ("https://api.github.com/repos/mmaitre314/", 200, pick),
            ("https://api.github.com/repos/trailofbits/", 200, fick),
            ("https://api.osv.dev/", 200, osv_t),
            ("https://jfrog.com/blog/feed/", 200, feed),
        ])
    }

    #[test]
    fn tickets_that_cannot_be_written_are_an_error_with_its_reason() {
        let unwritable = std::collections::BTreeMap::from([(vec![1u8], 1u8)]);
        let error = tickets_json(&unwritable).unwrap_err();
        assert!(error.starts_with("cannot write the tickets: "), "{error}");
        assert!(error.contains("key must be a string"), "{error}");
        assert_eq!(tickets_json(&[1u8]).unwrap(), "[\n  1\n]");
    }

    #[test]
    fn skips_count_and_total() {
        let mut s = Skips::default();
        s.add(Skips::OLDER);
        s.add(Skips::OLDER);
        s.add(Skips::NO_DATE);
        assert_eq!(s.total(), 3);
        assert_eq!(s.counts[Skips::OLDER], 2);
    }

    #[test]
    fn a_run_with_a_private_store_writes_each_new_records_private_half() {
        let root = archive("private-half");
        let mut opts = options(&root, None);
        let store = root.join("store");
        opts.private = Some(store.clone());
        let report = run(&full_fixtures(), &opts).unwrap();
        assert!(
            report.text.contains("private halves written: "),
            "{}",
            report.text
        );
        let public = validate::load(
            &root,
            &Taxonomy::load(&root.join("taxonomy/categories.toml")).unwrap(),
        )
        .unwrap();
        assert!(!public.records.is_empty());
        for r in &public.records {
            let path = store
                .join("records")
                .join(r.date.month_folder())
                .join(format!("{}.toml", r.id));
            let kept: toml::Table = fs::read_to_string(path).unwrap().parse().unwrap();
            assert!(!kept["summary"].as_str().unwrap().is_empty());
            assert_eq!(kept["id"].as_str(), Some(r.id.as_str()));
            let what = kept["changes"][0]["what"].as_str();
            assert_eq!(what, Some("Added by the daily collection."));
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_full_run_writes_records_rebuilds_and_writes_tickets() {
        let root = archive("full");
        let tickets = root.join("tickets.json");
        let report = run(&full_fixtures(), &options(&root, Some(tickets.clone()))).unwrap();
        assert!(
            report.text.contains("github advisories")
                || report.text.contains("GitHub security advisories")
        );
        assert!(report.text.contains("ticket summary"));
        assert_eq!(report.code, 0, "{}", report.text);
        let written: Vec<_> = fs::read_dir(root.join("records")).unwrap().collect();
        assert!(!written.is_empty());
        let loaded = validate::load(
            &root,
            &Taxonomy::load(&root.join("taxonomy/categories.toml")).unwrap(),
        )
        .unwrap();
        assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
        assert!(!loaded.records.is_empty());
        // What the collector wrote is exactly what the generator writes.
        assert!(crate::drift::check(&root, None).unwrap().is_empty());
        let json: Value = serde_json::from_str(&fs::read_to_string(&tickets).unwrap()).unwrap();
        assert_eq!(json["format"], "mti-ticket/1");
        assert_eq!(json["auto_merge"], true, "{}", report.text);
        assert!(json["tickets"].as_array().unwrap().is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_renamed_field_quarantines_its_source_and_exits_three() {
        let root = archive("drift");
        let tickets = root.join("tickets.json");
        let llama = include_str!("../../tests/fixtures/collect/gh-llama-repo.json")
            .replace("\"ghsa_id\"", "\"ghsa_ident\"");
        let report = run(
            &fixtures_with(&llama),
            &options(&root, Some(tickets.clone())),
        )
        .unwrap();
        assert_eq!(report.code, 3, "{}", report.text);
        assert!(
            report
                .text
                .contains("QUARANTINED ghsa (field ghsa_id): a JSON list of advisories"),
            "{}",
            report.text
        );
        let json: Value = serde_json::from_str(&fs::read_to_string(&tickets).unwrap()).unwrap();
        assert_eq!(json["format"], "mti-ticket/1");
        let drift = &json["drift"][0];
        assert_eq!(json["drift"].as_array().unwrap().len(), 1);
        assert_eq!(drift["kind"], "drift");
        assert_eq!(drift["source"], "ghsa");
        assert_eq!(drift["field"], "ghsa_id");
        assert_eq!(drift["severity"], "high");
        assert_eq!(drift["status"], "needs-operator");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_clean_run_has_no_drift_tickets() {
        let root = archive("clean");
        let tickets = root.join("tickets.json");
        run(&full_fixtures(), &options(&root, Some(tickets.clone()))).unwrap();
        let json: Value = serde_json::from_str(&fs::read_to_string(&tickets).unwrap()).unwrap();
        assert!(json["drift"].as_array().unwrap().is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_second_run_writes_nothing_new() {
        let root = archive("second");
        run(&full_fixtures(), &options(&root, None)).unwrap();
        let again = run(&full_fixtures(), &options(&root, None)).unwrap();
        assert!(again.text.contains("written: 0 records"), "{}", again.text);
        assert!(again.text.contains("already in the archive:"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_failing_source_is_named_and_the_exit_code_is_three() {
        let root = archive("partial");
        let fetch =
            full_fixtures().with_error(Canned::failing("https://api.osv.dev/", "timed out"));
        let report = run(&fetch, &options(&root, None)).unwrap();
        assert_eq!(report.code, 3);
        assert!(report.text.contains("FAILED"));
        assert!(report.text.contains("timed out"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_archive_with_problems_stops_the_run() {
        let root = archive("broken");
        fs::create_dir_all(root.join("records/2026-11")).unwrap();
        fs::write(root.join("records/2026-11/bad.md"), "no header").unwrap();
        let err = run(&full_fixtures(), &options(&root, None)).unwrap_err();
        assert!(err.contains("nothing is collected"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_missing_taxonomy_is_an_error() {
        let root = std::env::temp_dir().join(format!("mti-collect-{}-none", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let err = run(&Canned::new(vec![]), &options(&root, None)).unwrap_err();
        assert!(err.contains("cannot read the category file"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    /// Answers for one OSV advisory that no other source repeats, grade C.
    fn one_second_hand_advisory() -> Canned {
        let osv = r#"{"vulns":[{"id":"GHSA-zzzz-zzzz-zzzz","summary":"Remote code execution in the server","aliases":[],"published":"2026-03-01T00:00:00Z","database_specific":{"severity":"HIGH"}}]}"#;
        Canned::new(vec![
            ("https://api.osv.dev/", 200, osv),
            ("https://api.github.com/", 200, "[]"),
            ("https://jfrog.com/", 200, "<rss></rss>"),
        ])
    }

    #[test]
    fn a_held_candidate_is_written_and_ticketed_and_the_batch_does_not_merge() {
        let root = archive("held");
        let tickets = root.join("tickets.json");
        let report = run(
            &one_second_hand_advisory(),
            &options(&root, Some(tickets.clone())),
        )
        .unwrap();
        assert!(
            report.text.contains("auto merge: false (1 held"),
            "{}",
            report.text
        );
        let json: Value = serde_json::from_str(&fs::read_to_string(&tickets).unwrap()).unwrap();
        assert_eq!(json["auto_merge"], false);
        let ticket = &json["tickets"][0];
        assert_eq!(ticket["status"], "needs-operator");
        assert_eq!(ticket["grade"], "C");
        assert!(ticket["reason"]
            .as_str()
            .unwrap()
            .contains("grade C is below B"));
        let written = json["records"][0].as_str().unwrap();
        assert!(root
            .join("records/2026-03")
            .join(format!("{written}.md"))
            .exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_missing_readme_stops_the_run_after_the_write_with_its_path() {
        let root = archive("no-readme");
        fs::remove_file(root.join("README.md")).unwrap();
        let err = run(&one_second_hand_advisory(), &options(&root, None)).unwrap_err();
        assert!(
            err.contains("cannot read") && err.contains("README.md"),
            "{err}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_month_folder_that_cannot_be_created_is_named() {
        use std::os::unix::fs::PermissionsExt;
        let root = archive("no-folder");
        let records = root.join("records");
        fs::set_permissions(&records, fs::Permissions::from_mode(0o555)).unwrap();
        let err = run(&one_second_hand_advisory(), &options(&root, None)).unwrap_err();
        fs::set_permissions(&records, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(err.contains("cannot create"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_record_file_that_cannot_be_written_is_named() {
        use std::os::unix::fs::PermissionsExt;
        let root = archive("no-file");
        let folder = root.join("records/2026-03");
        fs::create_dir_all(&folder).unwrap();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
        let err = run(&one_second_hand_advisory(), &options(&root, None)).unwrap_err();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(err.contains("cannot write"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_ticket_file_that_cannot_be_written_is_an_error() {
        let root = archive("ticket-path");
        let bad = root.join("no-such-folder").join("tickets.json");
        let err = run(&full_fixtures(), &options(&root, Some(bad))).unwrap_err();
        assert!(err.contains("cannot write"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn known_records_block_duplicates_by_url_id_and_advisory() {
        let c = Candidate {
            kind: candidate::RUNTIME,
            url: "https://example.org/a/".into(),
            title: "t".into(),
            date: Date::parse("2026-01-02").unwrap(),
            categories: vec![],
            layer: "other".into(),
            severity: "low".into(),
            confidence: 'B',
            poc: false,
            disputed: false,
            subjects: vec![],
            affected: vec![],
            sources: vec![],
            summary: String::new(),
            advisory_ids: vec!["GHSA-aaaa-bbbb-cccc".into()],
            defaulted: vec![],
        };
        let mut known = Known::default();
        assert!(!known.is_duplicate(&c));
        known.remember(&c);
        assert!(known.is_duplicate(&c));
        let same_url = Candidate {
            url: "https://EXAMPLE.org/a".into(),
            advisory_ids: vec![],
            ..c.clone()
        };
        assert!(known.is_duplicate(&same_url));
        let same_advisory = Candidate {
            url: "https://other.example/x".into(),
            ..c.clone()
        };
        assert!(known.is_duplicate(&same_advisory));
    }

    #[test]
    fn helpers_report_kinds_and_malicious_candidates() {
        let base = Candidate {
            kind: MALICIOUS,
            url: "https://e.x/1".into(),
            title: String::new(),
            date: Date::parse("2026-01-02").unwrap(),
            categories: vec![],
            layer: "file".into(),
            severity: "high".into(),
            confidence: 'B',
            poc: false,
            disputed: false,
            subjects: vec![],
            affected: vec![],
            sources: vec![],
            summary: String::new(),
            advisory_ids: vec![],
            defaulted: vec![],
        };
        assert!(is_malicious(&base));
        assert_eq!(by_kind(&[base.clone(), base]).get(MALICIOUS), Some(&2));
    }

    const WITHDRAWN_ADVISORY: &str = "[{\"ghsa_id\":\"GHSA-zzzz-zzzz-zzzz\",\"html_url\":\"https://github.com/advisories/GHSA-zzzz-zzzz-zzzz\",\"summary\":\"Remote code execution in the server\",\"published_at\":\"2026-03-01T00:00:00Z\",\"withdrawn_at\":\"2026-12-26T00:00:00Z\"}]";

    /// A run that collects the one second hand advisory, then a run whose GitHub
    /// answer withdraws that same advisory.
    fn withdrawn_after_a_run(name: &str, withdrawn_on: &str) -> (PathBuf, Result<Report, String>) {
        let root = archive(name);
        run(&one_second_hand_advisory(), &options(&root, None)).unwrap();
        let withdrawn = WITHDRAWN_ADVISORY.replace("2026-12-26T00:00:00Z", withdrawn_on);
        let fetch = Canned::new(vec![
            (
                "https://api.github.com/advisories?type=malware&ecosystem=npm",
                200,
                withdrawn.as_str(),
            ),
            ("https://api.github.com/", 200, "[]"),
            ("https://api.osv.dev/", 200, "{}"),
            ("https://jfrog.com/", 200, "<rss></rss>"),
        ]);
        let result = run(&fetch, &options(&root, None));
        (root, result)
    }

    #[test]
    fn a_withdrawal_is_mirrored_into_the_record_that_names_its_advisory() {
        let (root, result) = withdrawn_after_a_run("withdrawn-mirror", "2026-12-26T00:00:00Z");
        let report = result.unwrap();
        assert!(
            report
                .text
                .contains("withdrawn advisories: 1 records corrected"),
            "{}",
            report.text
        );
        let folder = root.join("records/2026-03");
        let mut found = 0;
        for entry in fs::read_dir(&folder).unwrap() {
            let text = fs::read_to_string(entry.unwrap().path()).unwrap();
            if text.contains("withdrawn = true") {
                found += 1;
                assert!(text.contains("withdrawn_on = 2026-12-26"));
                assert!(text.contains("severity = \"low\""));
                assert!(text.contains("Withdrawn on 2026-12-26: its source withdrew the report."));
            }
        }
        assert_eq!(found, 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_withdrawal_dated_before_its_record_is_refused_and_says_why() {
        let (root, result) = withdrawn_after_a_run("withdrawn-early", "2026-02-01T00:00:00Z");
        let err = result.unwrap_err();
        assert!(err.contains("would not validate"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    /// Copies the record files a run wrote, as the workflow does for an open batch.
    fn hold_records(from: &Path, to: &Path) {
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.path().is_dir() {
                hold_records(&entry.path(), &target);
            } else {
                fs::create_dir_all(to).unwrap();
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    fn vllm_down() -> Canned {
        full_fixtures().with_error(Canned::failing(
            "https://api.github.com/repos/vllm-project/vllm/",
            "timed out",
        ))
    }

    fn run_json(fetch: &Canned, root: &Path, held: Option<PathBuf>) -> (Report, Value) {
        let tickets = root.join("tickets.json");
        let mut options = options(root, Some(tickets.clone()));
        options.held = held;
        let report = run(fetch, &options).unwrap();
        let json = serde_json::from_str(&fs::read_to_string(&tickets).unwrap()).unwrap();
        (report, json)
    }

    fn ids_held_for_the_source(json: &Value) -> Vec<String> {
        json["tickets"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| {
                t["reasons"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(policy::SOURCE_FAILED))
            })
            .map(|t| t["record_id"].as_str().unwrap().to_string())
            .collect()
    }

    fn tool(url: &str, versions: &str) -> Candidate {
        let named = candidate::NamedTool {
            hub: "npm".into(),
            package: "mcp-evil".into(),
            version: versions.into(),
        };
        let day = Date::parse("2026-12-24").unwrap();
        candidate::tool_candidate(named, url, "Malicious mcp-evil", day, "A publisher")
    }

    #[test]
    fn one_package_and_version_from_two_publishers_is_one_record() {
        let mut known = Known::default();
        known.remember(&tool("https://a.example/one", "1.0.0, 1.0.1"));
        assert!(known.is_duplicate(&tool("https://b.example/two", "1.0.1, 1.0.0")));
        assert!(!known.is_duplicate(&tool("https://b.example/two", "2.0.0")));

        let first = tool("https://a.example/one", "1.0.0");
        let text = first.render(Date::parse("2026-12-25").unwrap());
        let held = Known::from_records(&[record::parse(&text).unwrap()]);
        assert!(held.is_duplicate(&tool("https://b.example/two", "1.0.0")));

        let mut other = tool("https://c.example/three", "1.0.0");
        other.categories = vec!["MT-RUNNER-EXEC".into()];
        assert!(!held.is_duplicate(&other));
    }

    #[test]
    fn a_failed_source_holds_only_its_own_records() {
        let root = archive("partial-hold");
        let osv_down =
            full_fixtures().with_error(Canned::failing("https://api.osv.dev/", "timed out"));
        let (report, json) = run_json(&osv_down, &root, None);
        assert_eq!(report.code, 3);
        assert_eq!(json["auto_merge"], true, "{}", report.text);
        assert!(ids_held_for_the_source(&json).is_empty());

        let other = archive("partial-hold-github");
        let (report, json) = run_json(&vllm_down(), &other, None);
        assert_eq!(report.code, 3);
        assert!(
            !ids_held_for_the_source(&json).is_empty(),
            "{}",
            report.text
        );
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&other);
    }

    #[test]
    fn a_held_record_is_skipped_while_it_is_held_and_written_once_it_may_merge() {
        let first = archive("rolling-first");
        let (_, json) = run_json(&vllm_down(), &first, None);
        let waiting = ids_held_for_the_source(&json);
        assert!(!waiting.is_empty());
        let batch = archive("rolling-batch");
        hold_records(&first.join("records"), &batch.join("records"));

        let again = archive("rolling-again");
        let (report, json) = run_json(&vllm_down(), &again, Some(batch.clone()));
        assert!(
            report.text.contains("already held in an open batch: "),
            "{}",
            report.text
        );
        assert!(ids_held_for_the_source(&json).is_empty(), "{}", report.text);
        assert_eq!(json["tickets"], json!([]), "{}", report.text);

        let healed = archive("rolling-healed");
        let (_, json) = run_json(&full_fixtures(), &healed, Some(batch.clone()));
        let written: Vec<&str> = json["records"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        for id in &waiting {
            assert!(written.contains(&id.as_str()), "{id} was not released");
        }
        for dir in [first, batch, again, healed] {
            let _ = fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn a_broken_record_in_an_open_batch_stops_the_run() {
        let root = archive("held-broken");
        let batch = archive("held-broken-batch");
        fs::create_dir_all(batch.join("records/2026-11")).unwrap();
        fs::write(batch.join("records/2026-11/bad.md"), "no header").unwrap();
        let mut options = options(&root, None);
        options.held = Some(batch.clone());
        let err = run(&full_fixtures(), &options).unwrap_err();
        assert!(err.contains("a record in an open batch"), "{err}");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&batch);
    }
}

#[cfg(test)]
mod clawhub_wiring_tests {
    use super::fetch::canned::Canned;
    use super::*;

    fn options_with(path: Option<PathBuf>) -> Options {
        Options {
            root: PathBuf::from("."),
            since: Date::parse("2000-01-01").unwrap(),
            today: Date::parse("2026-12-25").unwrap(),
            github_token: None,
            tickets: None,
            clawhub_slugs: path,
            held: None,
            private: None,
        }
    }

    #[test]
    fn without_a_slug_file_the_source_does_not_run() {
        assert!(clawhub_run(&Canned::new(vec![]), &options_with(None)).is_none());
    }

    #[test]
    fn a_slug_file_runs_the_scan_over_its_slugs() {
        let path = std::env::temp_dir().join(format!("mti-wiring-{}.json", std::process::id()));
        std::fs::write(
            &path,
            r#"{"schema":1,"source":"clawhub-skills","slugs":["open-claw-cash"]}"#,
        )
        .unwrap();
        let body = include_str!("../../tests/fixtures/collect/clawhub-scan.json");
        let fetch = Canned::new(vec![("https://clawhub.ai/api/v1/skills/", 200, body)]);
        let run = clawhub_run(&fetch, &options_with(Some(path))).unwrap();
        assert_eq!(run.leads.len(), 1);
        assert!(run.errors.is_empty());
    }

    #[test]
    fn an_unreadable_slug_file_is_a_failed_source_with_its_reason() {
        let path = std::env::temp_dir().join("mti-wiring-missing.json");
        let run = clawhub_run(&Canned::new(vec![]), &options_with(Some(path))).unwrap();
        assert_eq!(run.name, "ClawHub scan verdicts");
        assert!(run.errors[0].contains("could not read the ClawHub slug file"));
        assert!(run.leads.is_empty());
    }
}
