//! Checks every record against the schema, the taxonomy and the content guard.
//! Records are read one at a time through a [`RecordSource`]. Nothing is written here.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::defang;
use crate::evidence::{self, FIRST_PARTY};
use crate::generate;
use crate::guard;
use crate::indicators;
use crate::record::{self, Record, SCHEMA_VERSION};
use crate::source::{FsRecords, RecordFile, RecordSource};
use crate::taxonomy::{Taxonomy, KINDS, LAYERS, SEVERITY};
use crate::Problem;

const CONFIDENCE: [&str; 4] = ["A", "B", "C", "D"];
const DATE_PRECISION: [&str; 4] = ["day", "month", "year", "unknown"];
const REAL_HARM: [&str; 3] = ["confirmed", "none-known", "unknown"];
const STATUS: [&str; 4] = ["live", "disabled", "removed", "unknown"];
const MAX_TITLE: usize = 200;

/// Every record that parsed, and every problem found on the way.
#[derive(Debug, Default)]
pub struct Loaded {
    pub records: Vec<Record>,
    pub problems: Vec<Problem>,
}

/// How many records parsed, and every problem found, with no record kept in memory.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Scan {
    pub count: usize,
    pub problems: Vec<Problem>,
}

/// Reads and checks the whole `records/` tree under `root`.
///
/// A missing `records/` folder is a fatal error. Every other fault is recorded
/// against the file that caused it, and the rest of the archive is still checked.
pub fn load(root: &Path, taxonomy: &Taxonomy) -> Result<Loaded, String> {
    let mut records = Vec::new();
    let problems = for_each(&FsRecords::new(root), taxonomy, &mut |record| {
        records.push(record)
    })?;
    Ok(Loaded { records, problems })
}

/// Checks the tree under `root` the same way as [`load`], but drops each record once it is checked.
pub fn scan(root: &Path, taxonomy: &Taxonomy) -> Result<Scan, String> {
    let mut count = 0;
    let problems = for_each(&FsRecords::new(root), taxonomy, &mut |_| count += 1)?;
    Ok(Scan { count, problems })
}

/// The record files that git reports as added, copied, modified or renamed since `rev`, in the
/// archive at `root`. Deleted files are left out, since there is nothing left to read.
pub fn changed_records(root: &Path, rev: &str) -> Result<BTreeSet<PathBuf>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "diff",
            "--name-only",
            "--relative",
            "--diff-filter=ACMR",
            rev,
            "--",
            "records",
        ])
        .output()
        .map_err(|e| format!("cannot run git in {}: {e}", root.display()))?;
    if !output.status.success() {
        return Err(format!(
            "git could not list the changes since {rev} in {}: {}",
            root.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| line.ends_with(".md"))
        .map(|line| root.join(line))
        .collect())
}

/// Checks only the record files in `changed`, as listed by [`changed_records`]. Layout problems
/// are still reported for the whole tree. A duplicate id is found only when both copies are
/// listed, so the weekly full sweep remains the check across the whole archive.
pub fn scan_changed(
    root: &Path,
    taxonomy: &Taxonomy,
    changed: &BTreeSet<PathBuf>,
) -> Result<Scan, String> {
    let mut count = 0;
    let source = Changed {
        inner: FsRecords::new(root),
        changed,
    };
    let problems = for_each(&source, taxonomy, &mut |_| count += 1)?;
    Ok(Scan { count, problems })
}

/// Lists every record file, but reads only the ones in `changed`.
struct Changed<'a> {
    inner: FsRecords,
    changed: &'a BTreeSet<PathBuf>,
}

impl RecordSource for Changed<'_> {
    fn files(&self) -> Result<(Vec<RecordFile>, Vec<Problem>), String> {
        let (files, problems) = self.inner.files()?;
        let kept = files
            .into_iter()
            .filter(|file| self.changed.contains(&file.path))
            .collect();
        Ok((kept, problems))
    }

    fn read(&self, file: &RecordFile) -> Result<String, String> {
        self.inner.read(file)
    }
}

/// Checks each record a source lists, in sorted id order, and hands every record that
/// parsed to `keep`. Returns the problems, sorted. A failing file is recorded and the rest are still checked.
pub fn for_each(
    source: &dyn RecordSource,
    taxonomy: &Taxonomy,
    keep: &mut dyn FnMut(Record),
) -> Result<Vec<Problem>, String> {
    let (files, mut problems) = source.files()?;
    let mut ids: Vec<(String, PathBuf)> = Vec::with_capacity(files.len());
    for file in files {
        let text = match source.read(&file) {
            Ok(text) => text,
            Err(reason) => {
                problems.push(problem(&file.path, reason));
                continue;
            }
        };
        let record = match record::parse(&text) {
            Ok(record) => record,
            Err(reason) => {
                problems.push(problem(&file.path, reason));
                continue;
            }
        };
        for reason in check(&record, &file.stem, &file.folder, taxonomy, &text) {
            problems.push(problem(&file.path, reason));
        }
        ids.push((record.id.clone(), file.path.clone()));
        keep(record);
    }
    // Sorting the ids puts every repeat next to its first use, so no set of every id is needed.
    ids.sort();
    for pair in ids.windows(2) {
        if pair[0].0 == pair[1].0 {
            problems.push(problem(
                &pair[1].1,
                format!(
                    "the id '{}' is already used by {}",
                    pair[1].0,
                    pair[0].1.display()
                ),
            ));
        }
    }
    problems.sort();
    Ok(problems)
}

fn problem(path: &Path, reason: String) -> Problem {
    Problem {
        path: path.to_path_buf(),
        reason,
    }
}

/// Every rule a single record must meet. Returns one reason per failed rule.
pub fn check(
    rec: &Record,
    stem: &str,
    folder: &str,
    taxonomy: &Taxonomy,
    text: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    check_identity(rec, stem, folder, &mut out);
    check_enums(rec, &mut out);
    check_dates(rec, &mut out);
    check_categories(rec, taxonomy, &mut out);
    check_subjects(rec, &mut out);
    check_sources(rec, &mut out);
    check_body(rec, &mut out);
    check_schema(rec, &mut out);
    check_indicators(rec, &mut out);
    check_evidence(rec, &mut out);
    check_analyst(rec, &mut out);
    check_withdrawn(rec, &mut out);
    check_file_hashes(rec, &mut out);
    check_public(rec, &mut out);
    check_non_commercial(rec, &mut out);
    check_held(rec, &mut out);
    check_links(rec, text, &mut out);
    for reason in guard::scan(text)
        .into_iter()
        .chain(guard::scan_commands(&guard::outside_descriptions(text)))
    {
        out.push(format!("the content guard refuses this file: {reason}"));
    }
    out
}

/// A public record is read on a page that links addresses, so none that opens the reported
/// artefact may stand raw in it. The reason names the line and never the address.
fn check_links(rec: &Record, text: &str, out: &mut Vec<String>) {
    if rec.schema_version < 5 {
        return;
    }
    for line in defang::exposed(rec, text) {
        out.push(format!(
            "line {line} holds a dangerous link raw; the generator writes it defanged"
        ));
    }
}

/// The repositories whose terms allow non commercial use only.
const NON_COMMERCIAL: &str = include_str!("../taxonomy/non-commercial.txt");

/// A record about a non commercial model sells nothing, so it must be free in full.
fn check_non_commercial(rec: &Record, out: &mut Vec<String>) {
    if rec.free_in_full {
        return;
    }
    for subject in rec.subjects.iter().filter(|s| s.hub == "huggingface") {
        if NON_COMMERCIAL
            .lines()
            .any(|line| line.trim().eq_ignore_ascii_case(&subject.repo))
        {
            out.push(format!(
                "'{}' allows non commercial use only, so the record needs free_in_full = true",
                subject.repo
            ));
        }
    }
}

/// Repositories whose publisher asks that nothing be published about them yet. A line is
/// taken out by hand once its publisher has released the model.
const HELD: &str = include_str!("../taxonomy/held.txt");

fn check_held(rec: &Record, out: &mut Vec<String>) {
    for subject in rec.subjects.iter().filter(|s| s.hub == "huggingface") {
        if HELD
            .lines()
            .any(|line| line.trim().eq_ignore_ascii_case(&subject.repo))
        {
            out.push(format!(
                "nothing may be published about '{}' yet; see taxonomy/held.txt",
                subject.repo
            ));
        }
    }
}

/// The free text of a record must hold no file hash. The structured fields have no place for
/// one, and the two digests an `[evidence]` table carries are of our rules and scan, not a file.
fn check_file_hashes(rec: &Record, out: &mut Vec<String>) {
    let mut texts: Vec<(&str, &str)> = vec![
        ("title", &rec.title),
        ("public line", &rec.public_line),
        ("body", &rec.body),
    ];
    texts.extend(rec.sources.iter().map(|s| ("sources", s.url.as_str())));
    texts.push(("affected_who", &rec.affected_who));
    if let Some(evidence) = &rec.evidence {
        texts.extend(evidence.observed.iter().map(|f| ("observed", f.as_str())));
        texts.push(("second_reader", &evidence.second_reader));
    }
    for (name, text) in texts {
        if guard::holds_file_hash(text) {
            out.push(format!(
                "the {name} holds a file hash; file hashes are not published"
            ));
        }
    }
}

/// The rules of the public record, which starts at schema 5: it carries its line and none of
/// what belongs to the paid view.
fn check_public(rec: &Record, out: &mut Vec<String>) {
    if rec.schema_version < 5 {
        return;
    }
    let line = &rec.public_line;
    if line.trim().is_empty() || line.chars().count() > generate::MAX_PUBLIC_LINE {
        out.push(format!(
            "the public_line must have 1 to {} characters",
            generate::MAX_PUBLIC_LINE
        ));
    }
    if rec.modified_at.is_none() {
        out.push("a record needs the time it was last modified".into());
    }
    if !generate::VERDICTS.contains(&rec.verdict.as_str()) {
        out.push(format!(
            "verdict '{}' is not one of {}",
            rec.verdict,
            generate::VERDICTS.join(", ")
        ));
    }
    if rec.references.iter().any(|x| {
        !generate::REFERENCE_TYPES.contains(&x.kind.as_str()) || !x.url.starts_with("https://")
    }) {
        out.push("a reference needs a known type and an https address".into());
    }
    if !rec.score.is_empty()
        && !rec
            .score
            .parse::<f32>()
            .is_ok_and(|n| (0.0..=10.0).contains(&n))
    {
        out.push(format!(
            "score '{}' is not a number from 0 to 10",
            rec.score
        ));
    }
    if rec.cwe.iter().any(|c| {
        !c.strip_prefix("CWE-")
            .is_some_and(|n| n.parse::<u32>().is_ok())
    }) {
        out.push("every cwe entry reads CWE and a number".into());
    }
    if !rec.source_type.is_empty() && !generate::SOURCE_TYPES.contains(&rec.source_type.as_str()) {
        out.push(format!(
            "source_type '{}' is not one of {}",
            rec.source_type,
            generate::SOURCE_TYPES.join(", ")
        ));
    }
    for format in &rec.format {
        if !generate::known_format(format) {
            out.push(format!("'{format}' is not a known model format"));
        }
    }
    for alias in &rec.aliases {
        let shaped = alias
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !shaped || *alias == rec.id {
            out.push(format!("the alias '{alias}' is not an earlier id"));
        }
    }
    if rec.evidence.is_some() {
        out.push("an [evidence] table is not part of a public record".into());
    }
}

fn check_schema(rec: &Record, out: &mut Vec<String>) {
    if rec.schema_version == 0 || rec.schema_version > SCHEMA_VERSION {
        out.push(format!(
            "schema_version {} is not known; the newest is {SCHEMA_VERSION}",
            rec.schema_version
        ));
    }
    if rec.indicators.is_some() && rec.schema_version < 2 {
        out.push("an [indicators] table needs schema_version 2 or later".into());
    }
    if (rec.evidence.is_some() || rec.withdrawn || rec.withdrawn_on.is_some())
        && rec.schema_version < 3
    {
        out.push(
            "an [evidence] table, withdrawn or withdrawn_on needs schema_version 3 or later".into(),
        );
    }
}

/// A first party record (one published by Senbonzakura) carries its evidence,
/// and evidence only appears on a first party record.
fn check_evidence(rec: &Record, out: &mut Vec<String>) {
    let first_party = rec.sources.iter().any(|s| s.publisher == FIRST_PARTY);
    match (&rec.evidence, first_party) {
        (Some(found), true) => evidence::check(found, out),
        (Some(_), false) => out.push(format!(
            "an [evidence] table needs a source published by {FIRST_PARTY}"
        )),
        (None, true) if rec.schema_version < 5 => out.push(format!(
            "a record published by {FIRST_PARTY} needs an [evidence] table"
        )),
        (None, _) => {}
    }
}

/// An analyst is named only on a first party source, and only with a hand
/// analysis ticket in the record's evidence. A ticket without an analyst is refused.
fn check_analyst(rec: &Record, out: &mut Vec<String>) {
    let mut named = false;
    for source in &rec.sources {
        if let Some(analyst) = &source.analyst {
            named = true;
            if analyst.trim().is_empty() {
                out.push("an analyst must have a name".into());
            }
            if source.publisher != FIRST_PARTY {
                out.push(format!(
                    "an analyst can only be named on a source published by {FIRST_PARTY}"
                ));
            }
        }
    }
    let ticket = rec
        .evidence
        .as_ref()
        .and_then(|found| found.ticket.as_ref());
    if rec.schema_version >= 5 {
        return;
    }
    match (named, ticket.is_some()) {
        (true, false) => out.push(
            "an analyst needs a ticket under [evidence] that records the hand analysis".into(),
        ),
        (false, true) => out.push("an [evidence] ticket needs an analyst on a source".into()),
        _ => {}
    }
}

/// A withdrawn record is settled, dated, and says why in its Corrections.
fn check_withdrawn(rec: &Record, out: &mut Vec<String>) {
    if !rec.withdrawn {
        if rec.withdrawn_on.is_some() {
            out.push("withdrawn_on needs withdrawn = true".into());
        }
        return;
    }
    match &rec.withdrawn_on {
        None => out.push("a withdrawn record needs withdrawn_on".into()),
        Some(when) if *when < rec.date => out.push(format!(
            "withdrawn_on {when} comes before the date {}",
            rec.date
        )),
        Some(_) => {}
    }
    if rec.disputed {
        out.push("a withdrawn record is settled, so disputed must be false".into());
    }
    if rec.severity != record::WITHDRAWN_SEVERITY {
        out.push(format!(
            "a withdrawn record carries the severity '{}', not '{}'",
            record::WITHDRAWN_SEVERITY,
            rec.severity
        ));
    }
    if rec.schema_version >= 5 {
        if !rec.public_line.starts_with("Withdrawn") {
            out.push("the public_line of a withdrawn record starts with 'Withdrawn'".into());
        }
        return;
    }
    let opens_as_withdrawn = record::section(&rec.body, "## Summary")
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('>'))
        .is_some_and(|line| line.starts_with(record::WITHDRAWN_OPENING));
    if !opens_as_withdrawn {
        out.push(format!(
            "the summary of a withdrawn record starts with '{}' and gives the reason",
            record::WITHDRAWN_OPENING.trim_end()
        ));
    }
    let corrections = record::section(&rec.body, "## Corrections");
    let entries = corrections.replace("None yet.", "");
    if entries.trim().is_empty() {
        out.push("a withdrawn record needs its reason under ## Corrections".into());
    }
}

fn check_indicators(rec: &Record, out: &mut Vec<String>) {
    if let Some(found) = &rec.indicators {
        indicators::check(found, out);
    }
}

fn check_identity(rec: &Record, stem: &str, folder: &str, out: &mut Vec<String>) {
    if rec.id != stem {
        out.push(format!(
            "the id '{}' does not match the file name '{stem}.md'",
            rec.id
        ));
    }
    let date_text = rec.date.to_string();
    let slug_ok = rec.id.len() > date_text.len() + 1
        && rec.id.starts_with(&format!("{date_text}-"))
        && rec
            .id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !slug_ok {
        out.push(format!(
            "the id '{}' must be the date {date_text}, a hyphen, then lowercase letters, digits or hyphens",
            rec.id
        ));
    }
    if folder != rec.date.month_folder() {
        out.push(format!(
            "the month folder {folder} does not match the date {date_text}"
        ));
    }
    if rec.title.trim().is_empty() || rec.title.chars().count() > MAX_TITLE {
        out.push(format!("the title must have 1 to {MAX_TITLE} characters"));
    }
}

fn check_enums(rec: &Record, out: &mut Vec<String>) {
    let checks: [(&str, &str, &[&str]); 7] = [
        ("date_precision", &rec.date_precision, &DATE_PRECISION),
        ("layer", &rec.layer, &LAYERS),
        ("severity", &rec.severity, &SEVERITY),
        ("confidence", &rec.confidence, &CONFIDENCE),
        ("real_harm", &rec.real_harm, &REAL_HARM),
        ("status", &rec.status, &STATUS),
        ("kind", &rec.kind, &KINDS),
    ];
    for (field, value, allowed) in checks {
        if !allowed.contains(&value) {
            out.push(format!(
                "{field} '{value}' is not one of {}",
                allowed.join(", ")
            ));
        }
    }
    if rec.poc && rec.real_harm == "confirmed" {
        out.push("a proof of concept cannot have confirmed harm".into());
    }
}

fn check_dates(rec: &Record, out: &mut Vec<String>) {
    if rec.disclosed < rec.date {
        out.push(format!(
            "disclosed {} comes before the date {}",
            rec.disclosed, rec.date
        ));
    }
    if let Some(seen) = &rec.first_seen {
        if seen.day > rec.status_checked {
            out.push(format!(
                "first_seen {} comes after status_checked {}",
                seen.text, rec.status_checked
            ));
        }
    }
}

fn check_categories(rec: &Record, taxonomy: &Taxonomy, out: &mut Vec<String>) {
    if rec.categories.is_empty() {
        out.push("a record needs at least one category".into());
        return;
    }
    let mut fits_kind = false;
    for id in &rec.categories {
        match taxonomy.get(id) {
            None => out.push(format!("unknown category '{id}'")),
            Some(category) => {
                if category.kinds.iter().any(|k| k == &rec.kind) {
                    fits_kind = true;
                }
            }
        }
    }
    if !fits_kind {
        out.push(format!(
            "none of the categories fits the kind '{}'",
            rec.kind
        ));
    }
}

fn check_subjects(rec: &Record, out: &mut Vec<String>) {
    match rec.kind.as_str() {
        "malicious-model" if rec.subjects.is_empty() => {
            out.push("a malicious-model record needs a subject".into());
        }
        "runtime-vulnerability" if rec.affected.is_empty() => {
            out.push("a runtime-vulnerability record needs an affected product".into());
        }
        "malicious-skill" if rec.subjects.is_empty() => {
            out.push("a malicious-skill record needs a subject".into());
        }
        "supply-chain-incident" if rec.subjects.is_empty() && rec.affected.is_empty() => {
            out.push(
                "a supply-chain-incident record needs a subject or an affected product".into(),
            );
        }
        _ => {}
    }
    for subject in &rec.subjects {
        if subject.hub.trim().is_empty() || subject.repo.trim().is_empty() {
            out.push("every subject needs a hub and a repo".into());
        } else if subject.hub == "huggingface" && !subject.repo.contains('/') {
            out.push(format!(
                "the repo '{}' must be written owner/name",
                subject.repo
            ));
        }
        if subject.files.iter().any(|file| file.name.trim().is_empty()) {
            out.push("every files entry needs a name".into());
        }
    }
    for affected in &rec.affected {
        if affected.product.trim().is_empty() {
            out.push("every affected entry needs a product".into());
        }
        for id in &affected.ids {
            if !valid_advisory_id(id) {
                out.push(format!("'{id}' is not a CVE or GHSA id"));
            }
        }
    }
}

/// Whether an id is a CVE or GHSA identifier in the form the validator accepts.
pub fn valid_advisory_id(id: &str) -> bool {
    match id.strip_prefix("CVE-") {
        Some(rest) => rest.len() >= 9 && rest.bytes().all(|b| b.is_ascii_digit() || b == b'-'),
        None => match id.strip_prefix("GHSA-") {
            Some(rest) => {
                rest.len() == 14
                    && rest
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            }
            None => false,
        },
    }
}

fn check_sources(rec: &Record, out: &mut Vec<String>) {
    if rec.sources.is_empty() {
        out.push("a record needs at least one source".into());
    }
    for source in &rec.sources {
        let web = source.url.starts_with("https://") || source.url.starts_with("http://");
        if !web || source.url.contains(char::is_whitespace) {
            out.push(format!(
                "the source '{}' must be a web address with no spaces",
                source.url
            ));
        }
        if source.publisher.trim().is_empty() {
            out.push(format!("the source {} needs a publisher", source.url));
        }
    }
    let has_primary = rec.sources.iter().any(|s| s.primary);
    if (rec.confidence == "A" || rec.confidence == "B") && !has_primary {
        out.push(format!(
            "confidence {} needs at least one primary source",
            rec.confidence
        ));
    }
}

fn check_body(rec: &Record, out: &mut Vec<String>) {
    if rec.schema_version >= 5 {
        if !rec.body.lines().any(|line| line.trim_end() == "## Sources") {
            out.push("the body needs a '## Sources' section".into());
        }
        for heading in ["## Summary", "## Corrections"] {
            if rec.body.lines().any(|line| line.trim_end() == heading) {
                out.push(format!("a public record has no '{heading}' section"));
            }
        }
        return;
    }
    for heading in ["## Summary", "## Sources", "## Corrections"] {
        if !rec.body.lines().any(|line| line.trim_end() == heading) {
            out.push(format!("the body needs a '{heading}' section"));
        }
    }
    if rec.summary().is_empty() {
        out.push("the Summary section is empty".into());
    }
    let needs_warning = rec.disputed || rec.confidence == "C" || rec.confidence == "D";
    let warned = rec.body.lines().any(|line| line.starts_with("> Warning:"));
    if needs_warning && !warned {
        out.push(
            "a disputed record, or one with confidence C or D, needs a '> Warning:' line".into(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::tests::GOOD;

    fn taxonomy() -> Taxonomy {
        Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap()
    }

    fn reasons(text: &str) -> Vec<String> {
        let rec = record::parse(text).unwrap();
        let stem = rec.id.clone();
        let folder = rec.date.month_folder();
        check(&rec, &stem, &folder, &taxonomy(), text)
    }

    fn has(reasons: &[String], part: &str) -> bool {
        reasons.iter().any(|r| r.contains(part))
    }

    #[test]
    fn the_good_example_is_clean() {
        assert_eq!(reasons(GOOD), Vec::<String>::new());
    }

    #[test]
    fn a_wrong_file_name_or_folder_is_refused() {
        let rec = record::parse(GOOD).unwrap();
        let by_name = check(&rec, "other", "2026-11", &taxonomy(), GOOD);
        assert!(has(&by_name, "does not match the file name"));
        let by_folder = check(&rec, &rec.id, "2026-10", &taxonomy(), GOOD);
        assert!(has(&by_folder, "month folder"));
    }

    #[test]
    fn a_bad_id_shape_is_refused() {
        let bad = GOOD.replace("2026-11-27-example", "2026-11-27-Example");
        assert!(has(&reasons(&bad), "lowercase"));
        let bare = GOOD.replace("2026-11-27-example", "2026-11-27");
        assert!(has(&reasons(&bare), "must be the date"));
        let wrong_date = GOOD.replace("2026-11-27-example", "2026-11-26-example");
        assert!(has(&reasons(&wrong_date), "must be the date"));
    }

    #[test]
    fn enum_fields_are_checked() {
        for (from, to, field) in [
            ("kind = \"malicious-model\"", "kind = \"other\"", "kind"),
            (
                "date_precision = \"day\"",
                "date_precision = \"hour\"",
                "date_precision",
            ),
            ("layer = \"file\"", "layer = \"disk\"", "layer"),
            ("severity = \"critical\"", "severity = \"huge\"", "severity"),
            ("confidence = \"B\"", "confidence = \"Z\"", "confidence"),
            (
                "real_harm = \"none-known\"",
                "real_harm = \"lots\"",
                "real_harm",
            ),
            ("status = \"unknown\"", "status = \"gone-ish\"", "status"),
        ] {
            let bad = GOOD.replace(from, to);
            assert!(has(&reasons(&bad), field), "{field}");
        }
    }

    #[test]
    fn a_proof_of_concept_cannot_claim_confirmed_harm() {
        let bad = GOOD.replace("real_harm = \"none-known\"", "real_harm = \"confirmed\"");
        assert!(has(&reasons(&bad), "confirmed harm"));
    }

    #[test]
    fn disclosure_cannot_precede_the_event() {
        let bad = GOOD.replace("disclosed = 2026-11-27", "disclosed = 2026-11-01");
        assert!(has(&reasons(&bad), "comes before"));
    }

    #[test]
    fn first_seen_cannot_be_later_than_the_status_check() {
        let on_the_day = GOOD.replace(
            "disputed = false\n",
            "disputed = false\nfirst_seen = 2026-11-27T10:00:00Z\n",
        );
        assert!(!has(&reasons(&on_the_day), "first_seen"));
        let later = GOOD.replace(
            "disputed = false\n",
            "disputed = false\nfirst_seen = 2026-11-28T00:00:00Z\n",
        );
        assert!(has(
            &reasons(&later),
            "comes after status_checked 2026-11-27"
        ));
    }

    #[test]
    fn categories_must_exist_and_fit_the_kind() {
        let unknown = GOOD.replace("MT-EXEC-DESERIALISE", "MT-NOT-REAL");
        assert!(has(&reasons(&unknown), "unknown category"));
        let runner = GOOD.replace("MT-EXEC-DESERIALISE", "MT-RUNNER-EXEC");
        assert!(has(&reasons(&runner), "fits the kind"));
        let none = GOOD.replace("category = [\"MT-EXEC-DESERIALISE\"]", "category = []");
        assert!(has(&reasons(&none), "at least one category"));
    }

    #[test]
    fn a_malicious_model_needs_a_subject() {
        let no_subject = GOOD.split("\n[[subjects]]").next().unwrap().to_string()
            + "\n[[affected]]\nproduct = \"x\"\n"
            + &GOOD[GOOD.find("\n[[sources]]").unwrap()..];
        assert!(has(&reasons(&no_subject), "needs a subject"));
    }

    #[test]
    fn a_runtime_vulnerability_needs_an_affected_product() {
        let text = GOOD
            .replace(
                "kind = \"malicious-model\"",
                "kind = \"runtime-vulnerability\"",
            )
            .replace("MT-EXEC-DESERIALISE", "MT-RUNNER-EXEC");
        assert!(!has(&reasons(&text), "affected product"));
        let no_affected = GOOD.split("\n[[affected]]").next().unwrap().to_string()
            + &GOOD[GOOD.find("\n[[sources]]").unwrap()..];
        let no_affected = no_affected
            .replace(
                "kind = \"malicious-model\"",
                "kind = \"runtime-vulnerability\"",
            )
            .replace("MT-EXEC-DESERIALISE", "MT-RUNNER-EXEC");
        assert!(has(&reasons(&no_affected), "affected product"));
    }

    #[test]
    fn a_supply_chain_record_needs_a_subject_or_an_affected_product() {
        let text = GOOD
            .replace(
                "kind = \"malicious-model\"",
                "kind = \"supply-chain-incident\"",
            )
            .replace("MT-EXEC-DESERIALISE", "MT-SUPPLY-COMPROMISED")
            .replace("[[subjects]]", "[[nothing]]")
            .replace("[[affected]]", "[[nothing_else]]");
        assert!(has(&reasons(&text), "subject or an affected product"));
        let with_subject = GOOD
            .replace(
                "kind = \"malicious-model\"",
                "kind = \"supply-chain-incident\"",
            )
            .replace("MT-EXEC-DESERIALISE", "MT-SUPPLY-COMPROMISED");
        assert!(!has(
            &reasons(&with_subject),
            "subject or an affected product"
        ));
    }

    #[test]
    fn a_file_hash_in_free_text_is_refused() {
        let hash = "a".repeat(64);
        let cases = [
            ("First line.", "body"),
            ("An example", "title"),
            ("https://example.org/report", "sources"),
        ];
        for (from, part) in cases {
            let to = if part == "sources" {
                format!("{from}/{hash}")
            } else {
                format!("{from} {hash}")
            };
            let found = reasons(&GOOD.replacen(from, &to, 1));
            assert!(
                has(&found, &format!("the {part} holds a file hash")),
                "{part}"
            );
        }
    }

    #[test]
    fn subject_fields_are_checked() {
        let no_slash = GOOD.replace("repo = \"owner/name\"", "repo = \"name\"");
        assert!(has(&reasons(&no_slash), "owner/name"));
        let empty_hub = GOOD.replace("hub = \"huggingface\"", "hub = \"\"");
        assert!(has(&reasons(&empty_hub), "a hub and a repo"));
        let unnamed = GOOD.replace("name = \"model.pkl\"", "name = \" \"");
        assert!(has(&reasons(&unnamed), "needs a name"));
    }

    #[test]
    fn affected_fields_are_checked() {
        let no_product = GOOD.replace("product = \"Example runner\"", "product = \" \"");
        assert!(has(&reasons(&no_product), "needs a product"));
        let bad_id = GOOD.replace("CVE-2026-0001", "BUG-1");
        assert!(has(&reasons(&bad_id), "not a CVE or GHSA"));
        let ghsa = GOOD.replace("CVE-2026-0001", "GHSA-abcd-efgh-ijkl");
        assert!(!has(&reasons(&ghsa), "not a CVE or GHSA"));
        let bad_ghsa = GOOD.replace("CVE-2026-0001", "GHSA-short");
        assert!(has(&reasons(&bad_ghsa), "not a CVE or GHSA"));
        let bad_cve = GOOD.replace("CVE-2026-0001", "CVE-x");
        assert!(has(&reasons(&bad_cve), "not a CVE or GHSA"));
    }

    #[test]
    fn sources_must_be_web_addresses_with_a_publisher() {
        let not_web = GOOD.replace("https://example.org/report", "ftp://example.org/x");
        assert!(has(&reasons(&not_web), "web address"));
        let spaced = GOOD.replace("https://example.org/report", "https://example.org/a b");
        assert!(has(&reasons(&spaced), "no spaces"));
        let no_publisher = GOOD.replace("publisher = \"Example Labs\"", "publisher = \"\"");
        assert!(has(&reasons(&no_publisher), "needs a publisher"));
    }

    #[test]
    fn a_record_without_sources_is_refused() {
        let none = GOOD.split("\n[[sources]]").next().unwrap().to_string()
            + "\n+++\n\n## Summary\nX.\n## Sources\n## Corrections\n";
        assert!(has(&reasons(&none), "at least one source"));
    }

    #[test]
    fn confidence_a_or_b_needs_a_primary_source() {
        let secondary = GOOD.replace("primary = true", "primary = false");
        assert!(has(&reasons(&secondary), "primary source"));
        let c = secondary.replace("confidence = \"B\"", "confidence = \"C\"");
        assert!(!has(&reasons(&c), "primary source"));
        assert!(has(&reasons(&c), "'> Warning:'"));
    }

    #[test]
    fn disputed_or_low_confidence_needs_a_warning_line() {
        let disputed = GOOD.replace("disputed = false", "disputed = true");
        assert!(has(&reasons(&disputed), "'> Warning:'"));
        let warned = disputed.replace("## Corrections", "> Warning: contested.\n\n## Corrections");
        assert!(!has(&reasons(&warned), "'> Warning:'"));
    }

    #[test]
    fn the_required_sections_must_exist_and_the_summary_must_have_text() {
        let no_corr = GOOD.replace("## Corrections\n", "");
        assert!(has(&reasons(&no_corr), "'## Corrections'"));
        let empty_summary = GOOD.replace("First line.\nSecond line.\n", "\n");
        assert!(has(&reasons(&empty_summary), "Summary section is empty"));
    }

    #[test]
    fn the_guard_is_applied_to_the_whole_file() {
        let bad = GOOD.replace("First line.", "Run `curl x`.\n```\nfence\n```");
        assert!(has(&reasons(&bad), "content guard"));
    }

    #[test]
    fn a_title_and_summary_may_name_a_command_as_a_description() {
        let title = GOOD.replace("An example", "A hidden PowerShell line in a template");
        assert!(!has(&reasons(&title), "content guard"));
        let summary = GOOD.replace("First line.", "It runs powershell, curl and iex on load.");
        assert!(!has(&reasons(&summary), "content guard"));
    }

    #[test]
    fn a_command_outside_the_descriptions_is_still_refused() {
        let in_sources = GOOD.replace("Example Labs", "Example Labs curl x");
        assert!(has(&reasons(&in_sources), "command text 'curl'"));
        let in_corrections = GOOD.replace("## Corrections\n", "## Corrections\nRun iex now.\n");
        assert!(has(&reasons(&in_corrections), "command text 'iex'"));
    }

    #[test]
    fn a_long_title_is_refused() {
        let long = GOOD.replace("An example", &"x".repeat(MAX_TITLE + 1));
        assert!(has(&reasons(&long), "title must have"));
        let blank = GOOD.replace("An example", "  ");
        assert!(has(&reasons(&blank), "title must have"));
    }

    #[test]
    fn helper_predicates_cover_their_branches() {
        assert!(valid_advisory_id("CVE-2026-0001"));
        assert!(!valid_advisory_id("CVE-2026"));
        assert!(valid_advisory_id("GHSA-abcd-efgh-ijkl"));
        assert!(!valid_advisory_id("GHSA-ABCD-EFGH-IJKL"));
        assert!(!valid_advisory_id("OSV-1"));
    }

    #[test]
    fn a_repeated_id_is_reported_against_the_later_file() {
        let root = std::env::temp_dir().join(format!("mti-dup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let month = root.join("records").join("2026-11");
        std::fs::create_dir_all(&month).unwrap();
        std::fs::write(month.join("2026-11-27-example.md"), GOOD).unwrap();
        std::fs::write(month.join("2026-11-27-example-copy.md"), GOOD).unwrap();
        let loaded = load(&root, &taxonomy()).unwrap();
        assert_eq!(loaded.records.len(), 2);
        let duplicates: Vec<&Problem> = loaded
            .problems
            .iter()
            .filter(|p| p.reason.contains("is already used by"))
            .collect();
        assert_eq!(duplicates.len(), 1);
        // The ids sort equal, so the later path in sorted order is reported against the earlier.
        assert!(duplicates[0].path.ends_with("2026-11-27-example.md"));
        assert!(duplicates[0].reason.contains("2026-11-27-example-copy.md"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn scan_counts_records_and_keeps_none() {
        let root = std::env::temp_dir().join(format!("mti-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let month = root.join("records").join("2026-11");
        std::fs::create_dir_all(&month).unwrap();
        std::fs::write(month.join("2026-11-27-example.md"), GOOD).unwrap();
        std::fs::write(month.join("2026-11-28-broken.md"), "not a record").unwrap();
        let scanned = scan(&root, &taxonomy()).unwrap();
        assert_eq!(scanned.count, 1);
        assert_eq!(scanned.problems.len(), 1);
        assert!(scanned.problems[0].path.ends_with("2026-11-28-broken.md"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_record_that_cannot_be_read_is_a_problem_and_the_rest_are_checked() {
        let root = std::env::temp_dir().join(format!("mti-oversize-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let month = root.join("records").join("2026-11");
        std::fs::create_dir_all(&month).unwrap();
        let big = vec![b'a'; (crate::source::MAX_RECORD_BYTES + 1) as usize];
        std::fs::write(month.join("2026-11-26-big.md"), big).unwrap();
        std::fs::write(month.join("2026-11-27-example.md"), GOOD).unwrap();
        let loaded = load(&root, &taxonomy()).unwrap();
        assert_eq!(loaded.records.len(), 1);
        assert!(loaded
            .problems
            .iter()
            .any(|p| p.path.ends_with("2026-11-26-big.md") && p.reason.contains("over the")));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// GOOD with a schema version 2 declaration and an indicators table added.
    fn with_indicators(body: &str) -> String {
        GOOD.replace(
            "id = \"2026-11-27-example\"\n",
            "id = \"2026-11-27-example\"\nschema_version = 2\n",
        )
        .replace(
            "primary = true\n+++",
            &format!("primary = true\n\n{body}\n+++"),
        )
    }

    #[test]
    fn a_record_without_a_schema_version_is_version_one() {
        assert_eq!(record::parse(GOOD).unwrap().schema_version, 1);
        assert!(reasons(GOOD).is_empty());
    }

    #[test]
    fn a_version_two_record_with_clean_indicators_is_accepted() {
        let text = with_indicators("[indicators.network]\nip = [\"203.0.113[.]7\"]\n");
        assert!(reasons(&text).is_empty(), "{:?}", reasons(&text));
    }

    #[test]
    fn an_unknown_or_zero_schema_version_is_refused() {
        let future = GOOD.replace(
            "id = \"2026-11-27-example\"\n",
            "id = \"2026-11-27-example\"\nschema_version = 6\n",
        );
        assert!(has(&reasons(&future), "schema_version 6 is not known"));
        let zero = GOOD.replace(
            "id = \"2026-11-27-example\"\n",
            "id = \"2026-11-27-example\"\nschema_version = 0\n",
        );
        assert!(has(&reasons(&zero), "schema_version 0 is not known"));
    }

    #[test]
    fn indicators_need_schema_version_two() {
        let text = GOOD.replace(
            "primary = true\n+++",
            "primary = true\n\n[indicators.network]\nip = [\"203.0.113[.]7\"]\n+++",
        );
        assert!(has(&reasons(&text), "needs schema_version 2"));
    }

    #[test]
    fn a_bare_or_live_indicator_is_refused_in_the_record() {
        // Built from parts: the infra gate refuses a literal bare address.
        let bare_ip = ["203", "0", "113", "7"].join(".");
        let bare = with_indicators(&format!("[indicators.network]\nip = [\"{bare_ip}\"]\n"));
        assert!(has(&reasons(&bare), "indicators.network.ip"));
        assert!(has(&reasons(&bare), "is not defanged"));
        let live = with_indicators("[indicators.network]\nurl = [\"https://evil[.]example\"]\n");
        assert!(has(&reasons(&live), "is a live link"));
    }

    #[test]
    fn a_payload_field_in_the_record_is_refused_by_the_parser() {
        let text = with_indicators("[indicators.payload]\nbytes = \"x\"\n");
        let err = record::parse(&text).unwrap_err();
        assert!(err.contains("'payload'"));
    }

    #[test]
    fn indicators_that_are_not_a_table_are_refused_by_the_parser() {
        let text = GOOD.replace(
            "id = \"2026-11-27-example\"\n",
            "id = \"2026-11-27-example\"\nindicators = 3\n",
        );
        assert!(record::parse(&text)
            .unwrap_err()
            .contains("'indicators' must be a table"));
    }

    #[test]
    fn load_reports_missing_folder_and_bad_files() {
        let missing = Path::new("/nonexistent/mti-test-root");
        assert!(load(missing, &taxonomy())
            .unwrap_err()
            .contains("no records folder"));
    }
}

/// Tests for the version 3 schema: the malicious-skill kind, the skill and weight
/// categories, the [evidence] table of first party records, and withdrawals.
#[cfg(test)]
mod schema_v3_tests {
    use super::*;
    use crate::evidence::tests::sample as evidence_sample;
    use crate::record::tests::GOOD;

    fn taxonomy() -> Taxonomy {
        Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap()
    }

    fn reasons(text: &str) -> Vec<String> {
        let rec = record::parse(text).unwrap();
        let stem = rec.id.clone();
        let folder = rec.date.month_folder();
        check(&rec, &stem, &folder, &taxonomy(), text)
    }

    fn has(reasons: &[String], part: &str) -> bool {
        reasons.iter().any(|r| r.contains(part))
    }

    fn version_three(text: &str) -> String {
        text.replace(
            "id = \"2026-11-27-example\"\n",
            "id = \"2026-11-27-example\"\nschema_version = 3\n",
        )
    }

    fn without_subjects() -> String {
        let start = GOOD.find("[[subjects]]").unwrap();
        let end = GOOD.find("[[affected]]").unwrap();
        format!("{}{}", &GOOD[..start], &GOOD[end..])
    }

    fn skill() -> String {
        GOOD.replace("kind = \"malicious-model\"", "kind = \"malicious-skill\"")
            .replace("MT-EXEC-DESERIALISE", "MT-SKILL-EXEC")
    }

    fn first_party(evidence: Option<&str>) -> String {
        let mut text = version_three(GOOD).replace(
            "publisher = \"Example Labs\"",
            "publisher = \"Senbonzakura\"",
        );
        if let Some(table) = evidence {
            text = text.replace(
                "primary = true\n+++",
                &format!("primary = true\n\n{table}+++"),
            );
        }
        text
    }

    fn withdrawn(extra: &str, reason: &str) -> String {
        rated_as_withdrawn(&plain_withdrawn(extra, reason))
    }

    fn rated_as_withdrawn(text: &str) -> String {
        text.replace("severity = \"critical\"", "severity = \"low\"")
            .replace(
                "First line.",
                "This record is withdrawn because the report was wrong.",
            )
    }

    fn plain_withdrawn(extra: &str, reason: &str) -> String {
        version_three(GOOD)
            .replace("disputed = false\n", &format!("disputed = false\n{extra}"))
            .replace("## Corrections\n", &format!("## Corrections\n\n{reason}\n"))
    }

    #[test]
    fn a_malicious_skill_with_a_skill_category_is_clean() {
        assert!(reasons(&skill()).is_empty());
    }

    #[test]
    fn a_malicious_skill_needs_a_subject() {
        let text = without_subjects()
            .replace("kind = \"malicious-model\"", "kind = \"malicious-skill\"")
            .replace("MT-EXEC-DESERIALISE", "MT-SKILL-EXEC");
        assert!(has(
            &reasons(&text),
            "malicious-skill record needs a subject"
        ));
    }

    #[test]
    fn a_skill_category_does_not_fit_a_model_record() {
        let text = GOOD.replace("MT-EXEC-DESERIALISE", "MT-SKILL-EXEC");
        assert!(has(
            &reasons(&text),
            "none of the categories fits the kind 'malicious-model'"
        ));
    }

    #[test]
    fn the_weight_backdoor_fits_a_malicious_model() {
        let text = GOOD.replace("MT-EXEC-DESERIALISE", "MT-WEIGHT-BACKDOOR");
        assert!(reasons(&text).is_empty());
    }

    #[test]
    fn a_first_party_record_with_evidence_is_clean() {
        let text = first_party(Some(&evidence_sample()));
        assert!(reasons(&text).is_empty(), "{:?}", reasons(&text));
    }

    fn analysed(ticket: Option<&str>, analyst: &str) -> String {
        let mut evidence = evidence_sample();
        if let Some(ticket) = ticket {
            evidence.push_str(&format!("ticket = \"{ticket}\"\n"));
        }
        first_party(Some(&evidence)).replace(
            "primary = true\n",
            &format!("primary = true\nanalyst = \"{analyst}\"\n"),
        )
    }

    #[test]
    fn a_hand_analysed_record_with_a_ticket_is_clean() {
        let text = analysed(Some("HA-2026-0007"), "Jane Analyst");
        assert!(reasons(&text).is_empty(), "{:?}", reasons(&text));
    }

    #[test]
    fn an_analyst_without_a_ticket_is_refused() {
        let text = analysed(None, "Jane Analyst");
        assert!(has(&reasons(&text), "needs a ticket under [evidence]"));
    }

    #[test]
    fn an_analyst_must_have_a_name_on_a_first_party_source() {
        assert!(has(
            &reasons(&analysed(Some("HA-1"), "  ")),
            "must have a name"
        ));
        let outside = analysed(Some("HA-1"), "Jane Analyst").replace(
            "publisher = \"Senbonzakura\"",
            "publisher = \"Example Labs\"",
        );
        assert!(has(
            &reasons(&outside),
            "only be named on a source published by Senbonzakura"
        ));
    }

    #[test]
    fn a_ticket_without_an_analyst_is_refused() {
        let text = first_party(Some(&(evidence_sample() + "ticket = \"HA-1\"\n")));
        assert!(has(
            &reasons(&text),
            "an [evidence] ticket needs an analyst on a source"
        ));
    }

    #[test]
    fn a_ticket_is_shape_checked_inside_the_record() {
        let text = analysed(Some("bad ticket"), "Jane Analyst");
        assert!(has(&reasons(&text), "is not a ticket id"));
    }

    #[test]
    fn a_first_party_record_needs_evidence() {
        assert!(has(
            &reasons(&first_party(None)),
            "needs an [evidence] table"
        ));
    }

    #[test]
    fn evidence_needs_a_first_party_source() {
        let text = version_three(GOOD).replace(
            "primary = true\n+++",
            &format!("primary = true\n\n{}+++", evidence_sample()),
        );
        assert!(has(
            &reasons(&text),
            "needs a source published by Senbonzakura"
        ));
    }

    #[test]
    fn evidence_and_withdrawal_need_schema_version_three() {
        let evidence = first_party(Some(&evidence_sample()))
            .replace("schema_version = 3", "schema_version = 2");
        assert!(has(&reasons(&evidence), "needs schema_version 3"));
        let text = withdrawn(
            "withdrawn = true\nwithdrawn_on = 2026-12-01\n",
            "Our rule matched a harmless import.",
        )
        .replace("schema_version = 3", "schema_version = 2");
        assert!(has(&reasons(&text), "needs schema_version 3"));
    }

    #[test]
    fn a_bad_evidence_field_is_named_in_the_record() {
        let bad = evidence_sample().replace(
            "scanner_version = \"workbench 1.0.0\"",
            "scanner_version = \"\"",
        );
        let text = first_party(Some(&bad));
        assert!(has(&reasons(&text), "scanner version"));
    }

    #[test]
    fn a_withdrawn_record_with_its_reason_is_clean() {
        let text = withdrawn(
            "withdrawn = true\nwithdrawn_on = 2026-12-01\n",
            "Our rule matched a harmless import; we were wrong.",
        );
        assert!(reasons(&text).is_empty(), "{:?}", reasons(&text));
    }

    #[test]
    fn a_withdrawn_record_needs_a_date_on_or_after_its_date() {
        let missing = withdrawn("withdrawn = true\n", "Reason.");
        assert!(has(&reasons(&missing), "needs withdrawn_on"));
        let early = withdrawn("withdrawn = true\nwithdrawn_on = 2026-11-01\n", "Reason.");
        assert!(has(&reasons(&early), "comes before the date 2026-11-27"));
    }

    #[test]
    fn a_withdrawn_record_is_settled_and_explained() {
        let disputed = withdrawn("withdrawn = true\nwithdrawn_on = 2026-12-01\n", "Reason.")
            .replace("disputed = false", "disputed = true");
        assert!(has(&reasons(&disputed), "disputed must be false"));
        let unexplained = withdrawn("withdrawn = true\nwithdrawn_on = 2026-12-01\n", "None yet.");
        assert!(has(
            &reasons(&unexplained),
            "needs its reason under ## Corrections"
        ));
    }

    #[test]
    fn a_withdrawn_record_carries_the_lowest_severity() {
        let extra = "withdrawn = true\nwithdrawn_on = 2026-12-01\n";
        let kept =
            withdrawn(extra, "Reason.").replace("severity = \"low\"", "severity = \"critical\"");
        assert!(has(
            &reasons(&kept),
            "carries the severity 'low', not 'critical'"
        ));
    }

    #[test]
    fn a_withdrawn_record_says_so_at_the_start_of_its_summary() {
        let extra = "withdrawn = true\nwithdrawn_on = 2026-12-01\n";
        let old = plain_withdrawn(extra, "Reason.")
            .replace("severity = \"critical\"", "severity = \"low\"");
        assert!(has(
            &reasons(&old),
            "starts with 'This record is withdrawn because'"
        ));
        let warned = withdrawn(extra, "Reason.").replace(
            "This record is withdrawn",
            "> Warning: second hand.\n\nThis record is withdrawn",
        );
        assert!(reasons(&warned).is_empty(), "{:?}", reasons(&warned));
    }

    #[test]
    fn a_record_that_is_not_withdrawn_may_be_rated_and_summarised_freely() {
        assert!(reasons(GOOD).is_empty());
    }

    #[test]
    fn withdrawn_on_without_withdrawn_is_refused() {
        let text = withdrawn("withdrawn_on = 2026-12-01\n", "Reason.");
        assert!(has(&reasons(&text), "withdrawn_on needs withdrawn = true"));
    }

    #[test]
    fn withdrawal_fields_must_have_the_right_types() {
        let flag = withdrawn("withdrawn = \"yes\"\n", "Reason.");
        assert!(record::parse(&flag).unwrap_err().contains("'withdrawn'"));
        let when = withdrawn("withdrawn = true\nwithdrawn_on = 3\n", "Reason.");
        assert!(record::parse(&when).unwrap_err().contains("'withdrawn_on'"));
    }

    #[test]
    fn a_version_three_record_without_new_fields_is_clean() {
        assert!(reasons(&version_three(GOOD)).is_empty());
    }
}

#[cfg(test)]
mod changed_tests {
    use super::*;
    use crate::record::tests::GOOD;
    use std::fs;

    fn taxonomy() -> Taxonomy {
        Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap()
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mti-changed-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(root: &Path, id: &str, text: &str) -> PathBuf {
        let folder = root.join("records/2026-11");
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join(format!("{id}.md"));
        fs::write(&path, text).unwrap();
        path
    }

    fn valid(id: &str) -> String {
        GOOD.replace("2026-11-27-example", id)
    }

    fn git(root: &Path, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(root)
            .args([
                "-c",
                "user.name=mti",
                "-c",
                "user.email=mti@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    #[test]
    fn only_the_changed_records_are_checked() {
        let root = scratch("scan");
        let good = write(&root, "2026-11-27-good", &valid("2026-11-27-good"));
        let broken = write(&root, "2026-11-27-bad", "not a record\n");
        let only_good: BTreeSet<PathBuf> = [good.clone()].into_iter().collect();
        let scan = scan_changed(&root, &taxonomy(), &only_good).unwrap();
        assert_eq!(scan.count, 1);
        assert!(scan.problems.is_empty(), "{:?}", scan.problems);
        let only_broken: BTreeSet<PathBuf> = [broken.clone()].into_iter().collect();
        let scan = scan_changed(&root, &taxonomy(), &only_broken).unwrap();
        assert_eq!(scan.count, 0);
        assert_eq!(scan.problems.len(), 1);
        assert_eq!(scan.problems[0].path, broken);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn layout_problems_are_reported_even_when_no_record_changed() {
        let root = scratch("layout");
        write(&root, "2026-11-27-good", &valid("2026-11-27-good"));
        fs::write(root.join("records/2026-11/notes.txt"), "stray\n").unwrap();
        let scan = scan_changed(&root, &taxonomy(), &BTreeSet::new()).unwrap();
        assert_eq!(scan.count, 0);
        assert!(!scan.problems.is_empty());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn git_lists_the_record_files_changed_since_a_revision() {
        let root = scratch("git");
        git(&root, &["init", "-q"]);
        let kept = write(&root, "2026-11-27-kept", &valid("2026-11-27-kept"));
        let edited = write(&root, "2026-11-27-edited", &valid("2026-11-27-edited"));
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", "first"]);
        fs::write(&edited, valid("2026-11-27-edited") + "\n").unwrap();
        let added = write(&root, "2026-11-27-added", &valid("2026-11-27-added"));
        fs::write(root.join("README.md"), "not a record\n").unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", "second"]);
        let changed = changed_records(&root, "HEAD~1").unwrap();
        assert!(changed.contains(&edited), "{changed:?}");
        assert!(changed.contains(&added), "{changed:?}");
        assert!(!changed.contains(&kept), "{changed:?}");
        assert_eq!(changed.len(), 2, "{changed:?}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_revision_git_does_not_know_is_an_error() {
        let root = scratch("unknown-rev");
        git(&root, &["init", "-q"]);
        let reason = changed_records(&root, "no-such-revision").unwrap_err();
        assert!(
            reason.contains("could not list the changes since no-such-revision"),
            "{reason}"
        );
        fs::remove_dir_all(&root).unwrap();
    }
}

#[cfg(test)]
mod public_tests {
    use super::*;
    use crate::generate::{self, tests::sample};

    fn reasons(rec: &Record) -> Vec<String> {
        let text = generate::render(rec);
        let parsed = record::parse(&text).unwrap();
        let taxonomy = Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap();
        check(
            &parsed,
            &parsed.id,
            &parsed.date.month_folder(),
            &taxonomy,
            &text,
        )
    }

    fn good() -> Record {
        let mut r = sample();
        r.modified_at = Some(record::FirstSeen {
            day: r.date,
            text: "2026-11-27T00:00:00Z".into(),
        });
        r
    }

    fn refused(rec: &Record, part: &str) {
        let found = reasons(rec);
        assert!(found.iter().any(|r| r.contains(part)), "{part}: {found:?}");
    }

    #[test]
    fn a_generated_record_is_clean() {
        assert_eq!(reasons(&good()), Vec::<String>::new());
    }

    #[test]
    fn the_public_rules_are_held() {
        let mut r = good();
        r.public_line = " ".into();
        refused(&r, "public_line must have");
        r.public_line = "x".repeat(generate::MAX_PUBLIC_LINE + 1);
        refused(&r, "public_line must have");
        let mut r = good();
        r.modified_at = None;
        refused(&r, "last modified");
        r.source_type = "rumour".into();
        refused(&r, "source_type 'rumour'");
        r.format = vec!["zip".into()];
        refused(&r, "not a known model format");
        r.verdict = "bad".into();
        refused(&r, "verdict 'bad'");
        r.references = vec![record::Reference {
            kind: "blog".into(),
            url: "https://x".into(),
        }];
        refused(&r, "a reference needs");
        r.score = "11".into();
        refused(&r, "score '11'");
        r.cwe = vec!["CWE".into()];
        refused(&r, "every cwe entry");
        r.aliases = vec!["Bad Alias".into()];
        refused(&r, "not an earlier id");
        r.aliases = vec![r.id.clone()];
        refused(&r, "not an earlier id");
    }

    #[test]
    fn a_withdrawn_public_record_says_so_in_its_line() {
        let mut r = good();
        r.withdrawn = true;
        r.withdrawn_on = Some(r.date);
        r.severity = "low".into();
        refused(&r, "starts with 'Withdrawn'");
        r.public_line = "Withdrawn: nothing was found.".into();
        assert_eq!(reasons(&r), Vec::<String>::new());
    }

    #[test]
    fn a_link_to_the_subject_is_refused_unless_it_is_defanged() {
        let mut r = good();
        r.sources[0].url = format!("https://huggingface.co/{}", r.subjects[0].repo);
        assert_eq!(reasons(&r), Vec::<String>::new());
        let written = generate::render(&r);
        let safe = defang::defang(&r.sources[0].url);
        assert!(
            written.contains(&format!("url = \"{safe}\"\n")),
            "{written}"
        );
        assert!(written.contains(&format!(": `{safe}`\n")), "{written}");
        assert!(!written.contains(&r.sources[0].url), "{written}");
        let parsed = record::parse(&written).unwrap();
        assert_eq!(parsed.sources[0].url, r.sources[0].url);

        // The form the generator wrote before: the address raw in the header and the list.
        let before = written
            .replace(&format!("`{safe}`"), &r.sources[0].url)
            .replace(&safe, &r.sources[0].url);
        let taxonomy = Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap();
        let found = check(
            &parsed,
            &parsed.id,
            &parsed.date.month_folder(),
            &taxonomy,
            &before,
        );
        assert_eq!(
            found
                .iter()
                .filter(|reason| reason.contains("dangerous link raw"))
                .count(),
            2,
            "{found:?}"
        );
        assert!(!found.iter().any(|reason| reason.contains("huggingface")));
    }

    #[test]
    fn a_public_record_has_no_summary_corrections_or_evidence() {
        let text = generate::render(&good());
        for (from, to, part) in [
            (
                "## Sources",
                "## Summary\nx\n\n## Sources",
                "no '## Summary'",
            ),
            (
                "## Sources",
                "## Corrections\nx\n\n## Sources",
                "no '## Corrections'",
            ),
            ("## Sources", "## Links", "needs a '## Sources'"),
        ] {
            let mut parsed = record::parse(&text).unwrap();
            parsed.body = parsed.body.replace(from, to);
            let mut out = Vec::new();
            check_body(&parsed, &mut out);
            assert!(out.iter().any(|r| r.contains(part)), "{part}: {out:?}");
        }
        let mut parsed = record::parse(&text).unwrap();
        parsed.evidence = crate::evidence::parse(
            crate::evidence::tests::sample()
                .parse::<toml::Table>()
                .unwrap()["evidence"]
                .as_table()
                .unwrap(),
        )
        .ok();
        let mut out = Vec::new();
        check_public(&parsed, &mut out);
        assert!(out.iter().any(|r| r.contains("[evidence]")), "{out:?}");
    }

    #[test]
    fn a_field_that_is_not_declared_is_refused_by_name() {
        let text = generate::render(&good());
        for (from, to, part) in [
            (
                "layer = ",
                "aikido_score = 1\nlayer = ",
                "the header has the field 'aikido_score'",
            ),
            (
                "repo = ",
                "extra = 1\nrepo = ",
                "subjects has the field 'extra'",
            ),
        ] {
            let err = record::parse(&text.replace(from, to)).unwrap_err();
            assert!(err.contains(part), "{err}");
        }
    }
}

#[cfg(test)]
mod non_commercial_tests {
    use super::*;
    use crate::record::tests::GOOD;

    fn reasons(text: &str) -> Vec<String> {
        let taxonomy = Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap();
        let rec = record::parse(text).unwrap();
        let folder = rec.date.month_folder();
        check(&rec, &rec.id, &folder, &taxonomy, text)
    }

    fn needs_flag(text: &str) -> bool {
        reasons(text)
            .iter()
            .any(|r| r.contains("needs free_in_full = true"))
    }

    #[test]
    fn a_non_commercial_model_must_be_free_in_full() {
        let named = GOOD.replace("owner/name", "coherelabs/Tiny-Aya-Water");
        assert!(needs_flag(&named));
        let flagged = named.replace(
            "disputed = false\n",
            "disputed = false\nfree_in_full = true\n",
        );
        assert!(!needs_flag(&flagged));
        assert!(record::parse(&flagged).unwrap().free_in_full);
    }

    #[test]
    fn other_models_and_other_hubs_need_no_flag() {
        assert!(!needs_flag(GOOD));
        let elsewhere = GOOD
            .replace("owner/name", "CohereLabs/tiny-aya-water")
            .replace("hub = \"huggingface\"", "hub = \"github\"");
        assert!(!needs_flag(&elsewhere));
    }

    #[test]
    fn every_listed_id_is_an_owner_and_a_name() {
        for line in NON_COMMERCIAL.lines() {
            assert_eq!(line.split('/').count(), 2, "{line}");
            assert_eq!(line.trim(), line);
        }
        assert_eq!(NON_COMMERCIAL.lines().count(), 18);
    }
}

#[cfg(test)]
mod held_tests {
    use super::*;
    use crate::record::tests::GOOD;

    fn held(text: &str) -> bool {
        let taxonomy = Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap();
        let rec = record::parse(text).unwrap();
        let folder = rec.date.month_folder();
        check(&rec, &rec.id, &folder, &taxonomy, text)
            .iter()
            .any(|r| r.contains("nothing may be published"))
    }

    #[test]
    fn a_record_naming_a_held_model_is_refused_even_when_free_in_full() {
        let named = GOOD
            .replace("owner/name", "AllenAI/olmo-research-preview-72B-A4B-base")
            .replace(
                "disputed = false\n",
                "disputed = false\nfree_in_full = true\n",
            );
        assert!(held(&named));
    }

    #[test]
    fn other_models_and_other_hubs_are_not_held() {
        assert!(!held(GOOD));
        let elsewhere = GOOD
            .replace("owner/name", "allenai/Olmo-Research-Preview-72B-A4B-Base")
            .replace("hub = \"huggingface\"", "hub = \"github\"");
        assert!(!held(&elsewhere));
    }
}
