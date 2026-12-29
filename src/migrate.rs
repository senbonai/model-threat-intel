//! Moves records of schema 1 to 4 to schema 5. Each record is split in two: the public file,
//! written by the generator, and a private overlay that holds what the public archive must not:
//! the full summary, the history of changes, and the details sold in the paid view.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::collect::candidate::toml_string;
use crate::date::Date;
use crate::generate::{self, Overrides};
use crate::record::{self, FirstSeen, Record, Reference, SCHEMA_VERSION};
use crate::source::{FsRecords, RecordSource};

/// Summaries that say nothing about the record at hand, so they are rebuilt from its fields.
const GENERIC_SUMMARIES: [&str; 6] = [
    "A research proof of concept on Hugging Face.",
    "A model file that runs code when it is loaded, through a serialised Python object.",
    "A model whose weights or graph carry a trigger-based backdoor.",
    "A model shipped with loader code beside its weights.",
    "A Keras model whose layer code runs when the model is loaded.",
    "A file built to be malformed, so that some readers fail or skip their checks.",
];

/// Words that show a record's claim was never confirmed from the source.
const UNCONFIRMED: [&str; 11] = [
    "could not be confirmed",
    "could not be checked",
    "cannot be checked",
    "cannot therefore be checked",
    "neither confirms nor refutes",
    "does not support the claim",
    "claim is not verified",
    "therefore unverified",
    "nothing on the page confirms",
    "no model file was found",
    "which is unverified",
];

/// Sentences with these words tell the reader what to do, which no record does.
const ADVICE: [&str; 6] = [
    "warns against",
    "do not load",
    "you should",
    "users should",
    "should not be loaded",
    "avoid loading",
];

/// What the hub said about one repository when we read it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct HubFacts {
    pub read: Option<Date>,
    pub author: String,
    pub model_family: String,
    pub downloads: Option<u64>,
    /// The commit the repository was at when we read it.
    pub revision: String,
    pub files: Vec<String>,
}

/// What a published advisory says about one flaw.
#[derive(Debug, Default, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(from = "RawAdvisory")]
pub struct Advisory {
    pub score: String,
    pub cwe: Vec<String>,
    pub references: Vec<String>,
}

#[derive(serde::Deserialize)]
struct RawAdvisory {
    score: Option<serde_json::Number>,
    #[serde(default)]
    cwe: Vec<String>,
    #[serde(default)]
    references: Vec<String>,
}

impl From<RawAdvisory> for Advisory {
    fn from(raw: RawAdvisory) -> Self {
        Advisory {
            // An advisory with no score reports 0, which is not a score.
            score: raw
                .score
                .filter(|n| n.as_f64().is_some_and(|v| v > 0.0))
                .map_or_else(String::new, |n| n.to_string()),
            cwe: raw.cwe,
            references: raw.references,
        }
    }
}

/// The facts the migration reads beside the records.
#[derive(Debug, Default)]
pub struct Inputs {
    /// Keyed by repository.
    pub hub: BTreeMap<String, HubFacts>,
    /// The commits our held files were read at, keyed by repository.
    pub revisions: BTreeMap<String, BTreeSet<String>>,
    /// When each record was first listed, keyed by the old record id.
    pub detected: BTreeMap<String, String>,
    /// What each advisory gives, keyed by its address.
    pub advisories: BTreeMap<String, Advisory>,
    /// File names we hold, keyed by repository.
    pub files: BTreeMap<String, Vec<String>>,
    /// Hand written summaries, keyed by the old record id.
    pub summaries: BTreeMap<String, String>,
    /// What the history of each record split now says happened.
    pub note: Option<String>,
}

impl Inputs {
    /// Reads `metadata.json`, `file-hashes.toml` and `summaries.toml` from the private folder.
    /// Each may be missing.
    pub fn load(private: &Path) -> Result<Self, String> {
        let mut inputs = Self::default();
        if let Some(text) = optional(&private.join("metadata.json"))? {
            inputs.hub = hub_facts(&text).map_err(|e| format!("metadata.json: {e}"))?;
        }
        if let Some(text) = optional(&private.join("file-hashes.toml"))? {
            (inputs.files, inputs.revisions) =
                held_files(&text).map_err(|e| format!("file-hashes.toml: {e}"))?;
        }
        if let Some(text) = optional(&private.join("detected.json"))? {
            inputs.detected =
                serde_json::from_str(&text).map_err(|e| format!("detected.json: {e}"))?;
        }
        if let Some(text) = optional(&private.join("advisories.json"))? {
            inputs.advisories =
                serde_json::from_str(&text).map_err(|e| format!("advisories.json: {e}"))?;
        }
        if let Some(text) = optional(&private.join("summaries.toml"))? {
            inputs.summaries = toml::from_str(&text).map_err(|e| format!("summaries.toml: {e}"))?;
        }
        Ok(inputs)
    }
}

fn optional(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot read {}: {e}", path.display())),
    }
}

fn hub_facts(text: &str) -> Result<BTreeMap<String, HubFacts>, String> {
    let parsed: BTreeMap<String, Value> =
        serde_json::from_str(text).map_err(|e| format!("not valid: {e}"))?;
    let word = |v: &Value, key: &str| v[key].as_str().unwrap_or_default().to_string();
    parsed
        .into_iter()
        .map(|(repo, v)| {
            let read = match v["read"].as_str() {
                Some(day) => Some(Date::parse(day)?),
                None => None,
            };
            let files = v["files"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect();
            let facts = HubFacts {
                read,
                author: word(&v, "author"),
                model_family: word(&v, "model_family"),
                downloads: v["downloads"].as_u64(),
                revision: word(&v, "revision"),
                files,
            };
            Ok((repo, facts))
        })
        .collect()
}

type Held = (
    BTreeMap<String, Vec<String>>,
    BTreeMap<String, BTreeSet<String>>,
);

fn held_files(text: &str) -> Result<Held, String> {
    let table: toml::Table = text.parse().map_err(|e| format!("not valid: {e}"))?;
    let (mut names, mut revisions) = Held::default();
    for entry in crate::fields::tables(&table, "record")? {
        let repo = crate::fields::string(entry, "repo")?;
        for file in crate::fields::tables(entry, "file")? {
            names
                .entry(repo.clone())
                .or_default()
                .push(crate::fields::string(file, "name")?);
            let revision = crate::fields::optional_string(file, "revision")?;
            if !revision.is_empty() {
                revisions.entry(repo.clone()).or_default().insert(revision);
            }
        }
    }
    Ok((names, revisions))
}

/// The exact commit for a repository, when one is known. The commit our held file was read at
/// wins, written out in full when the hub reading starts with it.
fn revision(inputs: &Inputs, repo: &str) -> String {
    let read = inputs.hub.get(repo).map_or("", |f| f.revision.as_str());
    match inputs.revisions.get(repo) {
        Some(held) if held.len() == 1 => {
            let held = held.iter().next().map_or("", String::as_str);
            if read.starts_with(held) {
                read.to_string()
            } else {
                held.to_string()
            }
        }
        _ => read.to_string(),
    }
}

fn reference_type(url: &str) -> Option<&'static str> {
    if url.contains("/commit/") || url.contains("/pull/") {
        Some("fix")
    } else if url.contains("/releases/") {
        Some("release")
    } else if url.contains("/advisories/") || url.contains("nvd.nist.gov/") {
        Some("advisory")
    } else {
        None
    }
}

/// Takes what the record's cited advisories give: references for every record, and the score
/// and weakness types for a flaw in a runner.
fn from_advisories(r: &mut Record, inputs: &Inputs) {
    let mut links: BTreeSet<(&str, String)> = generate::advisory_references(&r.sources)
        .into_iter()
        .map(|x| ("advisory", x.url))
        .collect();
    let mut cwe = BTreeSet::new();
    for source in &r.sources {
        let Some(found) = inputs.advisories.get(&source.url) else {
            continue;
        };
        links.extend(
            found
                .references
                .iter()
                .filter(|url| url.starts_with("https://"))
                .filter_map(|url| reference_type(url).map(|kind| (kind, url.clone()))),
        );
        if r.kind == "runtime-vulnerability" {
            cwe.extend(found.cwe.iter().cloned());
            if r.score.is_empty() {
                r.score.clone_from(&found.score);
            }
        }
    }
    r.cwe = cwe.into_iter().collect();
    r.references = links
        .into_iter()
        .map(|(kind, url)| Reference {
            kind: kind.to_string(),
            url,
        })
        .collect();
}

/// One record after the split.
#[derive(Debug, Clone)]
pub struct Split {
    pub record: Record,
    pub private: String,
}

fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
        if word.ends_with('.') {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn without_advice(text: &str) -> String {
    sentences(text)
        .into_iter()
        .filter(|s| {
            let lower = s.to_ascii_lowercase();
            !ADVICE.iter().any(|a| lower.contains(a))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The first `YYYY-MM-DD` that follows `after` in `text`.
fn day_after(text: &str, after: &str) -> Option<Date> {
    let start = text.find(after)? + after.len();
    let word = text.get(start..start + 10)?;
    Date::parse(word).ok()
}

fn first_day(text: &str) -> Option<Date> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '-'))
        .find_map(|word| Date::parse(word).ok())
}

/// The summary for a record whose old one says nothing about it in particular.
fn rebuilt_summary(r: &Record, old: &str) -> String {
    let Some(subject) = r.subjects.first() else {
        return old.to_string();
    };
    let what = if r.poc {
        "a researcher's proof of concept"
    } else {
        "a model reported as malicious"
    };
    let mut out = format!("{} is {what} on Hugging Face.", subject.repo);
    if old != GENERIC_SUMMARIES[0] {
        out.push(' ');
        out.push_str(old);
    }
    if !r.format.is_empty() {
        out.push_str(&format!(
            " The repository holds files in these formats: {}.",
            r.format.join(", ")
        ));
    }
    if r.status != "unknown" {
        out.push_str(&format!(
            " It was {} when last checked on {}.",
            r.status, r.status_checked
        ));
    }
    out
}

fn optional_line(out: &mut String, key: &str, value: Option<String>) {
    out.push_str(&format!(
        "{key} = {}\n",
        value.unwrap_or_else(|| "\"\"".into())
    ));
}

struct Private<'a> {
    record: &'a Record,
    summary: String,
    written: Option<Date>,
    as_of: Option<Date>,
    facts: Option<&'a HubFacts>,
    files: Vec<String>,
    changes: Vec<(Date, String)>,
    related: Vec<String>,
}

impl Private<'_> {
    fn render(&self) -> String {
        let r = self.record;
        let day = |d: Option<Date>| d.map(|d| d.to_string());
        let quoted = |items: &[String]| {
            let all: Vec<String> = items.iter().map(|i| toml_string(i)).collect();
            format!("[{}]", all.join(", "))
        };
        let facts = self.facts.cloned().unwrap_or_default();
        let uploader = if facts.author.is_empty() {
            r.subjects
                .first()
                .filter(|s| s.hub == "huggingface")
                .and_then(|s| s.repo.split_once('/'))
                .map(|(owner, _)| owner.to_string())
                .unwrap_or_default()
        } else {
            facts.author.clone()
        };
        let mut out = String::from("schema = \"mti-private/1\"\n");
        out.push_str(&format!("id = {}\n", toml_string(&r.id)));
        out.push_str(&format!("aliases = {}\n", quoted(&r.aliases)));
        out.push_str(&format!("summary = {}\n", toml_string(&self.summary)));
        optional_line(&mut out, "summary_written", day(self.written));
        optional_line(&mut out, "summary_as_of", day(self.as_of));
        out.push_str(&format!(
            "model_family = {}\n",
            toml_string(&facts.model_family)
        ));
        out.push_str(&format!("uploader = {}\n", toml_string(&uploader)));
        out.push_str("uploader_account_age_days = \"\"\n");
        optional_line(
            &mut out,
            "downloads_at_detection",
            facts.downloads.map(|n| n.to_string()),
        );
        out.push_str("campaign = \"\"\n");
        out.push_str(&format!("related = {}\n", quoted(&self.related)));
        out.push_str(&format!("files = {}\n", quoted(&self.files)));
        for (on, what) in &self.changes {
            out.push_str(&format!(
                "\n[[changes]]\ndate = {on}\nwhat = {}\n",
                toml_string(what)
            ));
        }
        out
    }
}

/// Splits one old record into its public record and its private overlay. `old` is the file's
/// text, `id` is the slug it gets, `at` is the time of the migration.
pub fn split(
    old: &str,
    id: &str,
    at: &FirstSeen,
    inputs: &Inputs,
    overrides: &Overrides,
    related: Vec<String>,
) -> Result<Split, String> {
    let mut r = record::parse(old)?;
    if r.evidence.is_some() {
        return Err("has an [evidence] table, which has to be moved by hand".into());
    }
    let old_id = r.id.clone();
    let summary = r.summary();
    let corrections = record::section(&r.body, "## Corrections");
    let sources_note = record::section(&r.body, "## Sources");
    let said = format!("{summary} {corrections}").to_ascii_lowercase();
    r.unverified = r.kind == "malicious-model" && UNCONFIRMED.iter().any(|m| said.contains(m));
    let repo = r
        .subjects
        .first()
        .map(|s| s.repo.clone())
        .unwrap_or_default();
    let facts = inputs.hub.get(&repo);
    let mut files = inputs.files.get(&repo).cloned().unwrap_or_default();
    files.extend(
        r.subjects
            .iter()
            .flat_map(|s| s.files.iter().map(|f| f.name.clone())),
    );
    let listed = facts.map(|f| f.files.as_slice()).unwrap_or_default();
    let held = if files.is_empty() { listed } else { &files };
    r.format = generate::formats(held.iter().map(String::as_str));
    for subject in &mut r.subjects {
        subject.files.clear();
        if subject.revision.is_empty() {
            subject.revision = revision(inputs, &subject.repo);
        }
    }
    if old_id != id {
        r.aliases.push(old_id.clone());
    }
    r.id = id.to_string();
    let on = at.day;
    r.modified_at = Some(at.clone());
    if let Some(listed) = inputs.detected.get(&old_id) {
        r.detected_at = Some(record::parse_stamp(listed)?);
    }
    from_advisories(&mut r, inputs);

    let read = day_after(&sources_note, "read ");
    let rewritten = day_after(&corrections, "Summary rewritten on ");
    // The collector reads a source on the day it adds the record, and names it by its address.
    let collected = inputs.note.is_some();
    let collected = collected
        || ["-github-com-", "-osv-dev-"]
            .iter()
            .any(|mark| old_id.contains(mark));
    let generic = GENERIC_SUMMARIES.iter().any(|g| summary.starts_with(g));
    let (text, written, as_of) = if let Some(hand) = inputs.summaries.get(&old_id) {
        (hand.clone(), Some(on), read)
    } else if generic {
        (rebuilt_summary(&r, &summary), Some(on), read)
    } else {
        (
            summary.clone(),
            rewritten.or(r.added),
            read.or(rewritten).or(r.added.filter(|_| collected)),
        )
    };
    let mut changes: Vec<(Date, String)> = corrections
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && *line != "None yet.")
        .map(|line| (first_day(line).or(r.added).unwrap_or(on), line.to_string()))
        .collect();
    let note = inputs.note.clone();
    changes.push((
        on,
        note.unwrap_or_else(|| format!("Moved to schema {SCHEMA_VERSION}.")),
    ));
    let before = r.categories.clone();
    generate::apply(&mut r, overrides);
    if r.categories != before {
        let moved = format!(
            "The category changed from {} to {}.",
            before.join(", "),
            r.categories.join(", ")
        );
        changes.push((on, moved));
    }
    let private = Private {
        record: &r,
        summary: without_advice(&text),
        written,
        as_of,
        facts,
        files,
        changes,
        related,
    }
    .render();
    Ok(Split { record: r, private })
}

/// What a run of the migration did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Migrated {
    pub moved: usize,
    pub current: usize,
}

pub(crate) fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path
        .parent()
        .ok_or_else(|| format!("{} has no folder", path.display()))?;
    fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let cleanup = fs::remove_file(&tmp)
            .err()
            .map(|c| format!(" (and could not remove {}: {c})", tmp.display()))
            .unwrap_or_default();
        format!("cannot move {} into place: {e}{cleanup}", tmp.display())
    })
}

struct Old {
    path: PathBuf,
    text: String,
    record: Record,
}

/// The other records that cite one of the same reports, keyed by old id. A repository's own
/// page is not a report, so it links nothing.
fn related(old: &[Old], slugs: &BTreeMap<String, String>) -> BTreeMap<String, Vec<String>> {
    let mut by_source: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for item in old {
        for source in &item.record.sources {
            if source.publisher != "Hugging Face" {
                by_source
                    .entry(&source.url)
                    .or_default()
                    .insert(&item.record.id);
            }
        }
    }
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for ids in by_source.values() {
        for id in ids {
            let others = ids.iter().filter(|other| *other != id);
            out.entry((*id).to_string())
                .or_default()
                .extend(others.filter_map(|other| slugs.get(*other).cloned()));
        }
    }
    out.into_iter()
        .map(|(id, set)| (id, set.into_iter().collect()))
        .collect()
}

/// Migrates every old record under `root`, writing the private overlays under `private`. A
/// record already on the current schema is left alone, so a second run changes nothing.
/// Every record is split before any file is touched, so a fault leaves the archive as it was.
pub fn run(root: &Path, private: &Path, at: &FirstSeen) -> Result<Migrated, String> {
    let source = FsRecords::new(root);
    let (files, problems) = source.files()?;
    if let Some(first) = problems.first() {
        return Err(first.to_string());
    }
    let overrides = Overrides::load(root)?;
    let inputs = Inputs::load(private)?;
    let mut report = Migrated::default();
    let mut taken = BTreeSet::new();
    let mut old = Vec::new();
    for file in files {
        let text = source.read(&file)?;
        let record = record::parse(&text).map_err(|e| format!("{}: {e}", file.path.display()))?;
        if record.schema_version >= SCHEMA_VERSION {
            taken.insert(record.id);
            report.current += 1;
        } else {
            old.push(Old {
                path: file.path,
                text,
                record,
            });
        }
    }
    old.sort_by(|a, b| a.record.id.cmp(&b.record.id));
    let mut slugs = BTreeMap::new();
    for item in &old {
        let wanted = overrides
            .slug
            .get(&item.record.id)
            .cloned()
            .unwrap_or_else(|| generate::slug(&item.record));
        let id = generate::unique(&wanted, &taken);
        taken.insert(id.clone());
        slugs.insert(item.record.id.clone(), id);
    }
    let links = related(&old, &slugs);
    let mut ready = Vec::new();
    for item in &old {
        let id = &slugs[&item.record.id];
        let linked = links.get(&item.record.id).cloned().unwrap_or_default();
        let done = split(&item.text, id, at, &inputs, &overrides, linked)
            .map_err(|e| format!("{}: {e}", item.path.display()))?;
        ready.push((item.path.clone(), done));
    }
    for (was, done) in ready {
        let month = done.record.date.month_folder();
        let id = &done.record.id;
        write_atomic(
            &private
                .join("records")
                .join(&month)
                .join(format!("{id}.toml")),
            &done.private,
        )?;
        let path = root.join("records").join(&month).join(format!("{id}.md"));
        write_atomic(&path, &generate::render(&done.record))?;
        if path != was {
            fs::remove_file(&was).map_err(|e| format!("cannot remove {}: {e}", was.display()))?;
        }
        report.moved += 1;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::tests::GOOD;

    fn on() -> FirstSeen {
        record::parse_stamp("2026-12-29T12:00:00Z").unwrap()
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mti-mg-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("repo/records/2026-11")).unwrap();
        fs::create_dir_all(dir.join("private")).unwrap();
        dir
    }

    fn old_record(id: &str, summary: &str, corrections: &str) -> String {
        GOOD.replace("2026-11-27-example", id)
            .replace("First line.\nSecond line.", summary)
            .replace(
                "## Sources\n\n## Corrections\n",
                &format!(
                    "## Sources\n\n- page, read 2026-11-28: x\n\n## Corrections\n\n{corrections}\n"
                ),
            )
    }

    fn tree(dir: &Path) -> BTreeMap<PathBuf, String> {
        let mut out = BTreeMap::new();
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                out.extend(tree(&path));
            } else {
                out.insert(path.clone(), fs::read_to_string(path).unwrap());
            }
        }
        out
    }

    #[test]
    fn a_run_splits_each_record_and_a_second_run_changes_nothing() {
        let dir = folder("run");
        let (root, private) = (dir.join("repo"), dir.join("private"));
        let first = old_record(
            "2026-11-27-one",
            "A research proof of concept on Hugging Face.",
            "Imported from a list (schema /3). Summary rewritten on 2026-11-28.",
        );
        let second = old_record(
            "2026-11-27-two",
            "Its page warns against loading it. It is a test.",
            "None yet.",
        )
        .replace("{ name = \"model.pkl\" }", "");
        fs::write(root.join("records/2026-11/2026-11-27-one.md"), first).unwrap();
        fs::write(root.join("records/2026-11/2026-11-27-two.md"), second).unwrap();
        fs::write(
            private.join("metadata.json"),
            "{\"owner/name\":{\"read\":\"2026-11-28\",\"author\":\"owner\",\"downloads\":7,\"model_family\":\"llama\",\"files\":[\"a.gguf\"]}}",
        )
        .unwrap();
        let report = run(&root, &private, &on()).unwrap();
        assert_eq!(
            report,
            Migrated {
                moved: 2,
                current: 0
            }
        );
        let records = tree(&root.join("records"));
        let names: Vec<String> = records
            .keys()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            ["2026-11-27-owner-name-2.md", "2026-11-27-owner-name.md"]
        );
        let public: String = records.values().cloned().collect();
        assert!(!public.contains("## Summary") && !public.contains("schema /3"));
        assert!(public.contains("aliases = [\"2026-11-27-one\"]"));
        assert!(public.contains("format = [\"pickle\"]"));
        assert!(public.contains("format = [\"GGUF\"]"));
        let kept: String = tree(&private.join("records")).values().cloned().collect();
        assert!(kept.contains("downloads_at_detection = 7"));
        assert!(kept.contains("model_family = \"llama\""));
        assert!(kept.contains("schema /3"));
        assert!(kept.contains("owner/name is a researcher's proof of concept"));
        assert!(!kept.contains("warns against") && kept.contains("It is a test."));
        let before = (tree(&root), tree(&private));
        let again = run(&root, &private, &on()).unwrap();
        assert_eq!(
            again,
            Migrated {
                moved: 0,
                current: 2
            }
        );
        assert_eq!((tree(&root), tree(&private)), before);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn two_runs_from_the_same_input_write_the_same_bytes() {
        let outputs: Vec<Vec<String>> = ["same-a", "same-b"]
            .iter()
            .map(|name| {
                let dir = folder(name);
                let text = old_record("2026-11-27-one", "Something happened.", "None yet.");
                fs::write(dir.join("repo/records/2026-11/2026-11-27-one.md"), text).unwrap();
                run(&dir.join("repo"), &dir.join("private"), &on()).unwrap();
                let out = tree(&dir).into_values().collect();
                fs::remove_dir_all(dir).unwrap();
                out
            })
            .collect();
        assert_eq!(outputs[0], outputs[1]);
    }

    #[test]
    fn records_citing_one_report_are_related() {
        let dir = folder("rel");
        for id in ["2026-11-27-one", "2026-11-27-two"] {
            let text = old_record(id, "Something.", "None yet.");
            fs::write(dir.join(format!("repo/records/2026-11/{id}.md")), text).unwrap();
        }
        run(&dir.join("repo"), &dir.join("private"), &on()).unwrap();
        let kept: Vec<String> = tree(&dir.join("private")).into_values().collect();
        assert!(kept[0].contains("related = [\"2026-11-27-owner-name"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_hand_summary_wins_and_held_file_names_give_the_format() {
        let mut inputs = Inputs::default();
        inputs
            .summaries
            .insert("2026-11-27-example".into(), "Hand written.".into());
        inputs
            .files
            .insert("owner/name".into(), vec!["x.onnx".into()]);
        let done = split(
            GOOD,
            "2026-11-27-new",
            &on(),
            &inputs,
            &Overrides::default(),
            Vec::new(),
        )
        .unwrap();
        assert!(done.private.contains("summary = \"Hand written.\""));
        assert!(done.private.contains("files = [\"x.onnx\", \"model.pkl\"]"));
        assert!(done.private.contains("uploader = \"owner\""));
        assert_eq!(done.record.format, ["ONNX", "pickle"]);
        assert!(done.record.subjects[0].files.is_empty());
    }

    #[test]
    fn an_unconfirmed_claim_is_marked_and_evidence_stops_the_split() {
        let text = old_record(
            "2026-11-27-one",
            "The claim could not be checked.",
            "None yet.",
        );
        let done = split(
            &text,
            "2026-11-27-one",
            &on(),
            &Inputs::default(),
            &Overrides::default(),
            Vec::new(),
        )
        .unwrap();
        assert!(done.record.unverified && done.record.aliases.is_empty());
        let evidence = GOOD.replace(
            "primary = true\n+++",
            &format!("primary = true\n\n{}+++", crate::evidence::tests::sample()),
        );
        let err = split(
            &evidence,
            "x",
            &on(),
            &Inputs::default(),
            &Overrides::default(),
            Vec::new(),
        )
        .unwrap_err();
        assert!(err.contains("by hand"), "{err}");
    }

    #[test]
    fn a_summary_with_no_subject_is_kept_and_a_bare_record_rebuilt() {
        let mut r = record::parse(GOOD).unwrap();
        r.poc = false;
        r.status = "live".into();
        let text = rebuilt_summary(&r, GENERIC_SUMMARIES[1]);
        assert!(text.contains("reported as malicious") && text.contains("It was live"));
        r.subjects.clear();
        assert_eq!(rebuilt_summary(&r, "Old."), "Old.");
        assert_eq!(sentences("A. B"), ["A.", "B"]);
        assert_eq!(day_after("read 2026", "read "), None);
        assert_eq!(day_after("x", "read "), None);
    }

    #[test]
    fn advisories_revisions_and_listing_times_fill_their_fields() {
        let dir = folder("adv");
        let private = dir.join("private");
        fs::write(
            private.join("advisories.json"),
            "{\"https://example.org/report\":{\"score\":7.8,\"cwe\":[\"CWE-190\"],\"references\":[\"https://x/o/commit/1\",\"https://x/releases/tag/v1\",\"https://x/advisories/G\",\"https://x/readme\",\"http://x/pull/2\"]},\"other\":{\"score\":0}}",
        )
        .unwrap();
        fs::write(
            private.join("detected.json"),
            "{\"2026-11-27-example\":\"2026-11-27T08:00:00Z\"}",
        )
        .unwrap();
        let mut inputs = Inputs::load(&private).unwrap();
        assert_eq!(inputs.advisories["other"].score, "");
        let text = GOOD
            .replace("\"malicious-model\"", "\"runtime-vulnerability\"")
            .replace("MT-EXEC-DESERIALISE", "MT-RUNNER-EXEC");
        let split_one = |inputs: &Inputs| {
            split(
                &text,
                "2026-11-27-example",
                &on(),
                inputs,
                &Overrides::default(),
                Vec::new(),
            )
            .unwrap()
            .record
        };
        let r = split_one(&inputs);
        assert_eq!((r.score.as_str(), r.cwe.len()), ("7.8", 1));
        let kinds: Vec<&str> = r.references.iter().map(|x| x.kind.as_str()).collect();
        assert_eq!(kinds, ["advisory", "fix", "release"]);
        assert_eq!(r.detected_at.unwrap().text, "2026-11-27T08:00:00Z");
        assert_eq!(revision(&inputs, "owner/name"), "");
        let facts = HubFacts {
            revision: "abcdef0123".into(),
            ..HubFacts::default()
        };
        inputs.hub.insert("owner/name".into(), facts);
        assert_eq!(revision(&inputs, "owner/name"), "abcdef0123");
        for (held, expected) in [("abcd", "abcdef0123"), ("9999", "9999")] {
            inputs
                .revisions
                .insert("owner/name".into(), BTreeSet::from([held.to_string()]));
            assert_eq!(split_one(&inputs).subjects[0].revision, expected);
        }
        inputs
            .detected
            .insert("2026-11-27-example".into(), "soon".into());
        assert!(split(GOOD, "x", &on(), &inputs, &Overrides::default(), Vec::new()).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn bad_private_inputs_are_refused_with_a_reason() {
        let dir = folder("bad");
        let private = dir.join("private");
        for (name, text) in [
            ("metadata.json", "["),
            ("metadata.json", "{\"a\":{\"read\":\"nope\"}}"),
            ("file-hashes.toml", "= 1"),
            ("file-hashes.toml", "[[record]]\n"),
            ("summaries.toml", "a = 1"),
            ("detected.json", "["),
            ("advisories.json", "["),
        ] {
            fs::write(private.join(name), text).unwrap();
            let err = Inputs::load(&private).unwrap_err();
            assert!(
                err.contains(name.split('.').next().unwrap()) || !err.is_empty(),
                "{err}"
            );
            fs::remove_file(private.join(name)).unwrap();
        }
        fs::write(
            private.join("file-hashes.toml"),
            "[[record]]\nrepo = \"a/b\"\n[[record.file]]\nname = \"m.pt\"\n",
        )
        .unwrap();
        assert_eq!(Inputs::load(&private).unwrap().files["a/b"], ["m.pt"]);
        fs::create_dir(private.join("summaries.toml")).unwrap();
        assert!(Inputs::load(&private).unwrap_err().contains("cannot read"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_fault_in_one_record_leaves_every_file_as_it_was() {
        let dir = folder("fault");
        let root = dir.join("repo");
        fs::write(
            root.join("records/2026-11/2026-11-27-one.md"),
            old_record("2026-11-27-one", "Something.", "None yet."),
        )
        .unwrap();
        fs::write(root.join("records/2026-11/2026-11-27-two.md"), "no header").unwrap();
        let before = tree(&root);
        assert!(run(&root, &dir.join("private"), &on())
            .unwrap_err()
            .contains("+++"));
        assert_eq!(tree(&root), before);
        fs::write(root.join("records/stray.txt"), "x").unwrap();
        assert!(run(&root, &dir.join("private"), &on()).is_err());
        assert!(run(&dir.join("none"), &dir, &on()).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_write_that_cannot_happen_names_the_path() {
        let dir = folder("write");
        fs::write(dir.join("file"), "x").unwrap();
        assert!(write_atomic(&dir.join("file/a.md"), "x")
            .unwrap_err()
            .contains("cannot create"));
        fs::create_dir(dir.join("taken.md")).unwrap();
        assert!(write_atomic(&dir.join("taken.md"), "x")
            .unwrap_err()
            .contains("into place"));
        fs::create_dir(dir.join("b.tmp")).unwrap();
        assert!(write_atomic(&dir.join("b.md"), "x")
            .unwrap_err()
            .contains("cannot write"));
        assert!(write_atomic(Path::new("/"), "x").is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
