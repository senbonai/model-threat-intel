//! Renders the generated files from the validated records. Output depends
//! only on the records and the taxonomy, so the same input gives the same bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{json, Map, Value};

use crate::indicators::Indicators;
use crate::record::Record;
use crate::taxonomy::Taxonomy;
use crate::Problem;

pub const BEGIN_MARKER: &str = "<!-- BEGIN:generated -->";
pub const END_MARKER: &str = "<!-- END:generated -->";
const NEWEST: usize = 20;
const CSV_HEADER: &str = "id,kind,date,title,categories,layer,severity,confidence,real_harm,poc,status,status_checked,subjects,sources";

/// Every generated file, keyed by its path relative to the archive root.
pub fn render(
    records: &[Record],
    taxonomy: &Taxonomy,
    readme: &str,
) -> Result<BTreeMap<String, String>, String> {
    let mut sorted: Vec<&Record> = records.iter().collect();
    sorted.sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
    let mut files = BTreeMap::new();
    files.insert("dist/feed.json".to_string(), feed(&sorted, taxonomy));
    files.insert("dist/records.csv".to_string(), csv(&sorted));
    files.insert("dist/stats.json".to_string(), stats(&sorted));
    files.insert("dist/sources.txt".to_string(), sources(&sorted));
    files.insert(
        "README.md".to_string(),
        readme_section(readme, &sorted, taxonomy)?,
    );
    Ok(files)
}

fn feed(records: &[&Record], taxonomy: &Taxonomy) -> String {
    let mut categories = Map::new();
    for category in taxonomy.all() {
        categories.insert(
            category.id.clone(),
            json!({
                "meaning": category.meaning,
                "layer": category.layer,
                "kinds": category.kinds,
                "automation": category.automation,
                "severity": category.severity,
                "severity_note": category.severity_note,
                "vendors": category.vendors,
                "mitre_techniques": category.mitre_techniques,
            }),
        );
    }
    let issued = records
        .iter()
        .map(|r| r.status_checked)
        .max()
        .map(|d| d.to_string());
    let items: Vec<Value> = records.iter().map(|r| record_json(r)).collect();
    let feed = json!({
        "schema_version": crate::record::SCHEMA_VERSION,
        "licence": "CC-BY-4.0",
        "count": records.len(),
        "issued": issued,
        "categories": categories,
        "records": items,
    });
    let mut text = serde_json::to_string_pretty(&feed).unwrap_or_default();
    text.push('\n');
    text
}

fn record_json(r: &Record) -> Value {
    let subjects: Vec<Value> = r
        .subjects
        .iter()
        .map(|s| {
            json!({
                "hub": s.hub,
                "repo": s.repo,
                "revision": s.revision,
                "files": s.files.iter().map(|f| json!({"sha256": f.sha256, "name": f.name})).collect::<Vec<_>>(),
            })
        })
        .collect();
    let affected: Vec<Value> = r
        .affected
        .iter()
        .map(|a| json!({"product": a.product, "versions": a.versions, "fixed": a.fixed, "ids": a.ids}))
        .collect();
    let sources: Vec<Value> = r
        .sources
        .iter()
        .map(|s| json!({"url": s.url, "publisher": s.publisher, "published": s.published.to_string(), "primary": s.primary}))
        .collect();
    json!({
        "id": r.id,
        "schema_version": r.schema_version,
        "kind": r.kind,
        "title": r.title,
        "date": r.date.to_string(),
        "date_precision": r.date_precision,
        "disclosed": r.disclosed.to_string(),
        "categories": r.categories,
        "layer": r.layer,
        "severity": r.severity,
        "confidence": r.confidence,
        "real_harm": r.real_harm,
        "poc": r.poc,
        "status": r.status,
        "status_checked": r.status_checked.to_string(),
        "disputed": r.disputed,
        "summary": r.summary(),
        "subjects": subjects,
        "affected": affected,
        "sources": sources,
        "indicators": r.indicators.as_ref().map(indicators_json),
    })
}

/// Every indicator group, with the fields a record left out written as empty.
/// A record without an indicators table gives `null`.
fn indicators_json(i: &Indicators) -> Value {
    json!({
        "network": {
            "ip": i.network.ip,
            "domain": i.network.domain,
            "url": i.network.url,
            "port": i.network.port,
        },
        "file": {
            "sha256": i.file.sha256,
            "tlsh": i.file.tlsh,
            "pickle_fingerprint": i.file.pickle_fingerprint,
        },
        "template": {
            "sha256": i.template.sha256,
            "constructs": i.template.constructs,
        },
        "account": {
            "uploader": i.account.uploader,
            "created": i.account.created.map(|d| d.to_string()),
        },
    })
}

fn csv(records: &[&Record]) -> String {
    let mut out = String::from(CSV_HEADER);
    out.push('\n');
    for r in records {
        let subjects = r
            .subjects
            .iter()
            .map(|s| format!("{}:{}", s.hub, s.repo))
            .collect::<Vec<_>>()
            .join("; ");
        let sources = r
            .sources
            .iter()
            .map(|s| s.url.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        let cells = [
            r.id.clone(),
            r.kind.clone(),
            r.date.to_string(),
            r.title.clone(),
            r.categories.join("; "),
            r.layer.clone(),
            r.severity.clone(),
            r.confidence.clone(),
            r.real_harm.clone(),
            r.poc.to_string(),
            r.status.clone(),
            r.status_checked.to_string(),
            subjects,
            sources,
        ];
        let row: Vec<String> = cells.iter().map(|c| csv_cell(c)).collect();
        out.push_str(&row.join(","));
        out.push('\n');
    }
    out
}

/// Quotes a cell and neutralises a leading formula character, so a spreadsheet
/// shows the text instead of running it.
fn csv_cell(text: &str) -> String {
    let safe = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{text}")
    } else {
        text.to_string()
    };
    format!("\"{}\"", safe.replace('"', "\"\""))
}

fn stats(records: &[&Record]) -> String {
    let by_category: Vec<String> = records
        .iter()
        .flat_map(|r| r.categories.iter().cloned())
        .collect();
    let by = |values: Vec<String>| -> Value {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for value in values {
            *counts.entry(value).or_insert(0) += 1;
        }
        json!(counts)
    };
    let value = json!({
        "count": records.len(),
        "proofs_of_concept": records.iter().filter(|r| r.poc).count(),
        "by_kind": by(records.iter().map(|r| r.kind.clone()).collect()),
        "by_category": by(by_category),
        "by_layer": by(records.iter().map(|r| r.layer.clone()).collect()),
        "by_severity": by(records.iter().map(|r| r.severity.clone()).collect()),
        "by_confidence": by(records.iter().map(|r| r.confidence.clone()).collect()),
        "by_real_harm": by(records.iter().map(|r| r.real_harm.clone()).collect()),
        "by_status": by(records.iter().map(|r| r.status.clone()).collect()),
        "by_month": by(records.iter().map(|r| r.date.month_folder()).collect()),
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

fn sources(records: &[&Record]) -> String {
    let urls: BTreeSet<&str> = records
        .iter()
        .flat_map(|r| r.sources.iter().map(|s| s.url.as_str()))
        .collect();
    let mut out = String::new();
    for url in urls {
        out.push_str(url);
        out.push('\n');
    }
    out
}

/// Replaces the text between the generated markers in the README.
fn readme_section(
    readme: &str,
    records: &[&Record],
    taxonomy: &Taxonomy,
) -> Result<String, String> {
    let start = readme
        .find(BEGIN_MARKER)
        .ok_or("README.md has no BEGIN:generated marker")?;
    let end = readme
        .find(END_MARKER)
        .ok_or("README.md has no END:generated marker")?;
    if end < start {
        return Err("README.md has its END:generated marker before its BEGIN marker".into());
    }
    let generated = generated_text(records, taxonomy);
    Ok(format!(
        "{}{BEGIN_MARKER}\n{generated}{}",
        &readme[..start],
        &readme[end..]
    ))
}

fn generated_text(records: &[&Record], taxonomy: &Taxonomy) -> String {
    let poc = records.iter().filter(|r| r.poc).count();
    let harm = records
        .iter()
        .filter(|r| r.real_harm == "confirmed")
        .count();
    let mut out = String::new();
    out.push_str("Generated by `mti build`. Do not edit this section by hand.\n\n");
    out.push_str(&format!(
        "**Records:** {}. **Proofs of concept:** {poc}. **Confirmed harm:** {harm}.\n\n",
        records.len()
    ));
    out.push_str("### Newest records\n\n");
    out.push_str("| Date | Record | Kind | Categories | Status |\n|---|---|---|---|---|\n");
    for r in records.iter().rev().take(NEWEST) {
        let link = format!("records/{}/{}.md", r.date.month_folder(), r.id);
        out.push_str(&format!(
            "| {} | [{}]({}) | {} | {} | {} |\n",
            r.date,
            table_text(&r.title),
            link,
            r.kind,
            r.categories.join(", "),
            r.status
        ));
    }
    out.push_str("\n### Categories\n\n");
    out.push_str("| Id | Meaning | Layer | Automation | Severity | Records | Vendor names |\n|---|---|---|---|---|---|---|\n");
    for category in taxonomy.all() {
        let count = records
            .iter()
            .filter(|r| r.categories.iter().any(|c| c == &category.id))
            .count();
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            category.id,
            table_text(&category.meaning),
            category.layer,
            category.automation,
            category.severity,
            count,
            vendor_text(category)
        ));
    }
    out.push('\n');
    out
}

fn vendor_text(category: &crate::taxonomy::Category) -> String {
    let labels = [
        ("jfrog", "JFrog"),
        ("modelscan", "ModelScan"),
        ("protectai", "Protect AI"),
        ("others", "Others"),
    ];
    let mut parts = Vec::new();
    for (key, label) in labels {
        if let Some(names) = category.vendors.get(key) {
            if !names.is_empty() {
                parts.push(format!("{label}: {}", names.join(", ")));
            }
        }
    }
    if parts.is_empty() {
        "none listed".to_string()
    } else {
        table_text(&parts.join("; "))
    }
}

fn table_text(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// Reports every generated file that is missing or differs from the disk.
pub fn check(root: &Path, files: &BTreeMap<String, String>) -> Vec<Problem> {
    let mut problems = Vec::new();
    for (relative, expected) in files {
        let path = root.join(relative);
        match fs::read(&path) {
            Ok(bytes) => {
                if bytes != expected.as_bytes() {
                    problems.push(problem(&path, "is out of date; run mti build"));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                problems.push(problem(&path, "is missing; run mti build"));
            }
            Err(e) => problems.push(problem(&path, &format!("cannot be read: {e}"))),
        }
    }
    problems
}

fn problem(path: &Path, reason: &str) -> Problem {
    Problem {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    }
}

/// Writes every file through a temporary name, so a crash never leaves a half
/// written output in place.
pub fn write(root: &Path, files: &BTreeMap<String, String>) -> Result<usize, String> {
    for (relative, content) in files {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        write_one(&path, content)?;
    }
    Ok(files.len())
}

fn write_one(path: &Path, content: &str) -> Result<(), String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = path.with_file_name(format!("{name}.tmp"));
    fs::write(&tmp, content).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let cleanup = match fs::remove_file(&tmp) {
            Ok(()) => String::new(),
            Err(c) => format!(" (and could not remove {}: {c})", tmp.display()),
        };
        format!("cannot move {} into place: {e}{cleanup}", tmp.display())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Date;
    use crate::record::{self, tests::GOOD};

    fn taxonomy() -> Taxonomy {
        Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap()
    }

    fn sample() -> Vec<Record> {
        let mut older = record::parse(GOOD).unwrap();
        older.id = "2026-11-20-older".into();
        older.date = Date::parse("2026-11-20").unwrap();
        older.disclosed = older.date;
        let newer = record::parse(GOOD).unwrap();
        vec![newer, older]
    }

    const README: &str =
        "# Title\n\nIntro.\n\n<!-- BEGIN:generated -->\nold\n<!-- END:generated -->\n\nFooter.\n";

    #[test]
    fn renders_every_file_in_a_fixed_order() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        let keys: Vec<&String> = files.keys().collect();
        assert_eq!(
            keys,
            vec![
                "README.md",
                "dist/feed.json",
                "dist/records.csv",
                "dist/sources.txt",
                "dist/stats.json"
            ]
        );
    }

    #[test]
    fn output_does_not_depend_on_input_order() {
        let mut reversed = sample();
        reversed.reverse();
        let a = render(&sample(), &taxonomy(), README).unwrap();
        let b = render(&reversed, &taxonomy(), README).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn feed_lists_records_and_the_vendor_names() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        let feed: Value = serde_json::from_str(&files["dist/feed.json"]).unwrap();
        assert_eq!(feed["count"], 2);
        assert_eq!(feed["licence"], "CC-BY-4.0");
        assert_eq!(feed["issued"], "2026-11-27");
        assert_eq!(feed["records"][0]["id"], "2026-11-20-older");
        assert_eq!(
            feed["categories"]["MT-EXEC-DESERIALISE"]["mitre_techniques"][0],
            "AML.T0011.000"
        );
        assert_eq!(
            feed["categories"]["MT-EXEC-DESERIALISE"]["vendors"]["jfrog"][0],
            "PICKLE-MALCODE"
        );
    }

    #[test]
    fn feed_exports_indicators_and_the_schema_version() {
        let mut records = sample();
        records[0].schema_version = 2;
        records[0].indicators = Some(crate::indicators::Indicators {
            network: crate::indicators::Network {
                ip: vec!["203.0.113[.]7".into()],
                port: vec![443],
                ..Default::default()
            },
            ..Default::default()
        });
        let files = render(&records, &taxonomy(), README).unwrap();
        let feed: Value = serde_json::from_str(&files["dist/feed.json"]).unwrap();
        assert_eq!(feed["schema_version"], 2);
        let with = &feed["records"][1];
        assert_eq!(with["schema_version"], 2);
        assert_eq!(with["indicators"]["network"]["ip"][0], "203.0.113[.]7");
        assert_eq!(with["indicators"]["network"]["port"][0], 443);
        assert_eq!(with["indicators"]["account"]["created"], Value::Null);
        assert_eq!(feed["records"][0]["schema_version"], 1);
        assert!(feed["records"][0]["indicators"].is_null());
    }

    #[test]
    fn an_empty_archive_has_no_issue_date() {
        let files = render(&[], &taxonomy(), README).unwrap();
        let feed: Value = serde_json::from_str(&files["dist/feed.json"]).unwrap();
        assert_eq!(feed["count"], 0);
        assert!(feed["issued"].is_null());
        assert_eq!(files["dist/sources.txt"], "");
    }

    #[test]
    fn stats_count_each_axis() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        let stats: Value = serde_json::from_str(&files["dist/stats.json"]).unwrap();
        assert_eq!(stats["count"], 2);
        assert_eq!(stats["proofs_of_concept"], 2);
        assert_eq!(stats["by_kind"]["malicious-model"], 2);
        assert_eq!(stats["by_month"]["2026-11"], 2);
        assert_eq!(stats["by_category"]["MT-EXEC-DESERIALISE"], 2);
    }

    #[test]
    fn csv_quotes_cells_and_neutralises_formulas() {
        assert_eq!(csv_cell("plain"), "\"plain\"");
        assert_eq!(csv_cell("a \"quote\""), "\"a \"\"quote\"\"\"");
        assert_eq!(csv_cell("=HYPERLINK(x)"), "\"'=HYPERLINK(x)\"");
        assert_eq!(csv_cell("+1"), "\"'+1\"");
        assert_eq!(csv_cell("-1"), "\"'-1\"");
        assert_eq!(csv_cell("@x"), "\"'@x\"");
        assert_eq!(csv_cell("\tx"), "\"'\tx\"");
        assert_eq!(csv_cell("\rx"), "\"'\rx\"");
        let files = render(&sample(), &taxonomy(), README).unwrap();
        assert!(files["dist/records.csv"].starts_with(CSV_HEADER));
        assert_eq!(files["dist/records.csv"].lines().count(), 3);
    }

    #[test]
    fn sources_are_unique_and_sorted() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        assert_eq!(files["dist/sources.txt"], "https://example.org/report\n");
    }

    #[test]
    fn the_readme_section_is_replaced_and_the_rest_kept() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        let readme = &files["README.md"];
        assert!(readme.starts_with("# Title\n\nIntro.\n\n<!-- BEGIN:generated -->\n"));
        assert!(readme.contains("**Records:** 2."));
        assert!(
            readme.contains("| 2026-11-27 | [An example](records/2026-11/2026-11-27-example.md)")
        );
        assert!(readme.contains("MT-EXEC-DESERIALISE"));
        assert!(readme.ends_with("<!-- END:generated -->\n\nFooter.\n"));
        assert!(!readme.contains("\nold\n"));
    }

    #[test]
    fn a_readme_without_markers_is_refused() {
        assert!(render(&[], &taxonomy(), "no markers")
            .unwrap_err()
            .contains("BEGIN"));
        let no_end = "<!-- BEGIN:generated -->\n";
        assert!(render(&[], &taxonomy(), no_end)
            .unwrap_err()
            .contains("END"));
        let reversed = "<!-- END:generated -->\n<!-- BEGIN:generated -->\n";
        assert!(render(&[], &taxonomy(), reversed)
            .unwrap_err()
            .contains("before its BEGIN"));
    }

    #[test]
    fn table_text_escapes_pipes_and_newlines() {
        assert_eq!(table_text("a|b\nc"), "a\\|b c");
    }

    #[test]
    fn a_category_with_no_vendor_names_says_so() {
        let mut category = taxonomy().get("MT-LOADER-CODE").unwrap().clone();
        category.vendors.clear();
        assert_eq!(vendor_text(&category), "none listed");
        let mut empty_lists = taxonomy().get("MT-LOADER-CODE").unwrap().clone();
        empty_lists.vendors.insert("jfrog".into(), vec![]);
        assert_eq!(vendor_text(&empty_lists), "none listed");
    }

    #[test]
    fn check_reports_missing_and_stale_files() {
        let dir = std::env::temp_dir().join("mti-build-check-unit");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut files = BTreeMap::new();
        files.insert("a.txt".to_string(), "new\n".to_string());
        let missing = check(&dir, &files);
        assert!(missing[0].reason.contains("missing"));
        fs::write(dir.join("a.txt"), "old\n").unwrap();
        assert!(check(&dir, &files)[0].reason.contains("out of date"));
        fs::write(dir.join("a.txt"), "new\n").unwrap();
        assert!(check(&dir, &files).is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn check_reports_an_unreadable_path() {
        let dir = std::env::temp_dir().join("mti-build-check-unreadable");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("a.txt")).unwrap();
        let mut files = BTreeMap::new();
        files.insert("a.txt".to_string(), "x".to_string());
        assert!(check(&dir, &files)[0].reason.contains("cannot be read"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn write_creates_folders_and_leaves_no_temporary_file() {
        let dir = std::env::temp_dir().join("mti-build-write-unit");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let files = render(&sample(), &taxonomy(), README).unwrap();
        assert_eq!(write(&dir, &files).unwrap(), 5);
        assert!(check(&dir, &files).is_empty());
        assert!(!dir.join("dist/feed.json.tmp").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn write_reports_a_failed_rename_and_the_temporary_name() {
        let dir = std::env::temp_dir().join("mti-build-write-fail");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("target")).unwrap();
        let err = write_one(&dir.join("target"), "x").unwrap_err();
        assert!(err.contains("cannot move"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn write_reports_a_folder_that_cannot_be_created() {
        let dir = std::env::temp_dir().join("mti-build-write-blocked");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("dist"), "a file, not a folder").unwrap();
        let mut files = BTreeMap::new();
        files.insert("dist/x.json".to_string(), "{}".to_string());
        assert!(write(&dir, &files).unwrap_err().contains("cannot create"));
        fs::remove_dir_all(&dir).unwrap();
    }
}
