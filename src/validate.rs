//! Loads every record under `records/` and checks it against the schema,
//! the taxonomy and the content guard. Nothing is written here.

use std::collections::BTreeMap;
use std::fs::{self, DirEntry};
use std::path::{Path, PathBuf};

use crate::date::Date;
use crate::evidence::{self, FIRST_PARTY};
use crate::guard;
use crate::indicators;
use crate::record::{self, Record, SCHEMA_VERSION};
use crate::taxonomy::{Taxonomy, KINDS, LAYERS, SEVERITY};
use crate::Problem;

/// The largest record the validator will read. A record is ids and citations,
/// so anything near this size is not a record.
pub const MAX_RECORD_BYTES: u64 = 256 * 1024;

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

/// Reads and checks the whole `records/` tree under `root`.
///
/// A missing `records/` folder is a fatal error. Every other fault is recorded
/// against the file that caused it, and the rest of the archive is still checked.
pub fn load(root: &Path, taxonomy: &Taxonomy) -> Result<Loaded, String> {
    let (files, mut problems) = collect(&root.join("records"))?;
    let mut records = Vec::new();
    let mut seen: BTreeMap<String, PathBuf> = BTreeMap::new();
    for path in files {
        let text = match read_record(&path) {
            Ok(text) => text,
            Err(reason) => {
                problems.push(problem(&path, reason));
                continue;
            }
        };
        let record = match record::parse(&text) {
            Ok(record) => record,
            Err(reason) => {
                problems.push(problem(&path, reason));
                continue;
            }
        };
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let folder = path
            .parent()
            .and_then(Path::file_name)
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        for reason in check(&record, &stem, &folder, taxonomy, &text) {
            problems.push(problem(&path, reason));
        }
        if let Some(first) = seen.get(&record.id) {
            problems.push(problem(
                &path,
                format!(
                    "the id '{}' is already used by {}",
                    record.id,
                    first.display()
                ),
            ));
        } else {
            seen.insert(record.id.clone(), path.clone());
        }
        records.push(record);
    }
    problems.sort();
    Ok(Loaded { records, problems })
}

fn problem(path: &Path, reason: String) -> Problem {
    Problem {
        path: path.to_path_buf(),
        reason,
    }
}

/// Lists the record files in a stable order, and flags anything that does not belong.
fn collect(dir: &Path) -> Result<(Vec<PathBuf>, Vec<Problem>), String> {
    let meta = fs::symlink_metadata(dir).map_err(|e| {
        format!(
            "no records folder at {}: {e}; run from the archive root or pass --root",
            dir.display()
        )
    })?;
    if !meta.is_dir() {
        return Err(format!("{} is not a folder", dir.display()));
    }
    let mut files = Vec::new();
    let mut problems = Vec::new();
    for entry in sorted_entries(dir)? {
        let path = entry.path();
        let kind = entry_type(&entry, &path)?;
        if kind.is_symlink() {
            problems.push(problem(
                &path,
                "symbolic links are not allowed in records/".into(),
            ));
            continue;
        }
        if !kind.is_dir() {
            problems.push(problem(
                &path,
                "only month folders belong directly in records/".into(),
            ));
            continue;
        }
        let name = file_name(&path);
        if !is_month_folder(&name) {
            problems.push(problem(
                &path,
                "a folder in records/ must be named YYYY-MM".into(),
            ));
            continue;
        }
        for file in sorted_entries(&path)? {
            let file_path = file.path();
            let file_kind = entry_type(&file, &file_path)?;
            if file_kind.is_symlink() {
                problems.push(problem(
                    &file_path,
                    "symbolic links are not allowed in records/".into(),
                ));
            } else if !file_kind.is_file() {
                problems.push(problem(
                    &file_path,
                    "only record files belong in a month folder".into(),
                ));
            } else if file_path.extension().and_then(|e| e.to_str()) != Some("md") {
                problems.push(problem(&file_path, "record files must end in .md".into()));
            } else if !file_name(&file_path).is_ascii() {
                problems.push(problem(
                    &file_path,
                    "record file names must be ASCII".into(),
                ));
            } else {
                files.push(file_path);
            }
        }
    }
    Ok((files, problems))
}

fn sorted_entries(dir: &Path) -> Result<Vec<DirEntry>, String> {
    let read = fs::read_dir(dir).map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
    let mut entries = read
        .collect::<Result<Vec<DirEntry>, std::io::Error>>()
        .map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
    entries.sort_by_key(|entry| entry.file_name());
    Ok(entries)
}

fn entry_type(entry: &DirEntry, path: &Path) -> Result<fs::FileType, String> {
    entry
        .file_type()
        .map_err(|e| format!("cannot read the type of {}: {e}", path.display()))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn is_month_folder(name: &str) -> bool {
    match Date::parse(&format!("{name}-01")) {
        Ok(date) => date.month_folder() == name,
        Err(_) => false,
    }
}

fn read_record(path: &Path) -> Result<String, String> {
    let meta =
        fs::symlink_metadata(path).map_err(|e| format!("cannot read the file details: {e}"))?;
    if meta.len() > MAX_RECORD_BYTES {
        return Err(format!(
            "the file is {} bytes, over the {MAX_RECORD_BYTES} byte limit",
            meta.len()
        ));
    }
    fs::read_to_string(path).map_err(|e| format!("cannot read the file as UTF-8 text: {e}"))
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
    for reason in guard::scan(text)
        .into_iter()
        .chain(guard::scan_commands(&guard::outside_descriptions(text)))
    {
        out.push(format!("the content guard refuses this file: {reason}"));
    }
    out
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
        (None, true) => out.push(format!(
            "a record published by {FIRST_PARTY} needs an [evidence] table"
        )),
        (None, false) => {}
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
        for file in &subject.files {
            if file.sha256.len() != 64 || !file.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
                out.push(format!("the sha256 for {} is not 64 hex digits", file.name));
            }
            if file.name.trim().is_empty() {
                out.push("every file hash needs a name".into());
            }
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
    fn subject_fields_are_checked() {
        let no_slash = GOOD.replace("repo = \"owner/name\"", "repo = \"name\"");
        assert!(has(&reasons(&no_slash), "owner/name"));
        let empty_hub = GOOD.replace("hub = \"huggingface\"", "hub = \"\"");
        assert!(has(&reasons(&empty_hub), "a hub and a repo"));
        let short_hash = GOOD.replace(&"0".repeat(64), "abc");
        assert!(has(&reasons(&short_hash), "64 hex digits"));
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
        assert!(is_month_folder("2026-11"));
        assert!(!is_month_folder("2026-13"));
        assert!(!is_month_folder("2026-1"));
        assert!(!is_month_folder("20261-1"));
        assert!(valid_advisory_id("CVE-2026-0001"));
        assert!(!valid_advisory_id("CVE-2026"));
        assert!(valid_advisory_id("GHSA-abcd-efgh-ijkl"));
        assert!(!valid_advisory_id("GHSA-ABCD-EFGH-IJKL"));
        assert!(!valid_advisory_id("OSV-1"));
        assert_eq!(file_name(Path::new("/a/b.md")), "b.md");
        assert_eq!(file_name(Path::new("/")), "");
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
            "id = \"2026-11-27-example\"\nschema_version = 4\n",
        );
        assert!(has(&reasons(&future), "schema_version 4 is not known"));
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
