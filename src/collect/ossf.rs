//! The OpenSSF malicious package reports: OSV records with MAL- ids, kept in
//! the repository under `osv/malicious/{ecosystem}/{package}/`. The repository
//! is read through its git trees, one tree per folder, because the contents
//! API caps a directory listing at 1,000 entries. Only package folders whose
//! name passes the agent gate are opened, and only their report files are
//! read. A report that lists the versions of its package becomes a malicious
//! tool record in the MT-TOOL-MALICIOUS category; any other report stays a lead.

use std::thread;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};

use super::candidate::{tool_candidate, NamedTool};
use super::fetch::{expect_ok, Fetch};
use super::osv::schema_drift;
use super::source::{self, passes_agent_gate, run_source, Contract, Drift, Outcome, Unit};
use super::{Skips, SourceRun};
use crate::date::Date;

const REPO: &str = "https://api.github.com/repos/ossf/malicious-packages";
const RAW: &str = "https://raw.githubusercontent.com/ossf/malicious-packages/main";
/// The most gated package folders one run opens, so one run stays bounded.
pub const MAX_GATED_PACKAGES: usize = 200;

const CONTRACT: Contract = Contract {
    shape: "git trees of osv/malicious/{npm,PyPI} with OSV reports of schema 1.x",
};

/// The ecosystem folders read, under `osv/malicious`.
pub const ECOSYSTEMS: [&str; 2] = ["npm", "PyPI"];

#[derive(Debug, Deserialize)]
struct Tree {
    tree: Vec<Entry>,
    truncated: bool,
}

#[derive(Debug, Deserialize)]
struct Entry {
    path: String,
    #[serde(rename = "type")]
    kind: String,
    sha: String,
}

/// One report as read: the ecosystem, the package folder and the OSV record.
#[derive(Debug, Deserialize)]
pub struct Report {
    ecosystem: String,
    package: String,
    record: Record,
}

#[derive(Debug, Deserialize)]
pub struct Record {
    id: String,
    summary: Option<String>,
    published: Option<String>,
    schema_version: Option<String>,
    #[serde(default)]
    affected: Vec<Affected>,
}

/// One affected entry of an OSV record: the package and the versions it lists.
#[derive(Debug, Deserialize)]
pub struct Affected {
    package: Option<AffectedPackage>,
    #[serde(default)]
    versions: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AffectedPackage {
    name: String,
}

/// The versions a report lists for its package, joined for the record, or `None`
/// when the report lists none. A range alone is not a version, so it is not used.
fn listed_versions(record: &Record, package: &str) -> Option<String> {
    let versions: Vec<&str> = record
        .affected
        .iter()
        .filter(|entry| entry.package.as_ref().is_some_and(|p| p.name == package))
        .flat_map(|entry| entry.versions.iter().map(String::as_str))
        .collect();
    if versions.is_empty() {
        None
    } else {
        Some(versions.join(", "))
    }
}

/// The OpenSSF adapter. `pause` is the wait between requests, so the reads stay polite.
pub struct Ossf {
    pub pause: Duration,
}

/// Reads every ecosystem. A failing ecosystem is recorded and the others still run.
pub fn collect(fetch: &dyn Fetch, pause: Duration, since: Date) -> SourceRun {
    run_source(&Ossf { pause }, fetch, since)
}

impl Ossf {
    fn get(&self, web: &dyn Fetch, url: &str) -> Result<String, String> {
        if !self.pause.is_zero() {
            thread::sleep(self.pause);
        }
        let headers = [("Accept", "application/vnd.github+json".to_string())];
        web.get(url, &headers)
            .and_then(|reply| expect_ok(url, reply))
    }

    fn tree(&self, web: &dyn Fetch, sha: &str) -> Result<Tree, String> {
        let url = format!("{REPO}/git/trees/{sha}");
        let body = self.get(web, &url)?;
        let tree: Tree = serde_json::from_str(&body)
            .map_err(|e| format!("{url}: the tree is not in the expected form ({e})"))?;
        if tree.truncated {
            return Err(format!("{url}: the tree is truncated, so it is not read"));
        }
        Ok(tree)
    }

    /// The sha of the child folder or file `name` in a tree, or a plain reason.
    fn child<'a>(tree: &'a Tree, name: &str, kind: &str) -> Result<&'a Entry, String> {
        tree.tree
            .iter()
            .find(|entry| entry.path == name && entry.kind == kind)
            .ok_or_else(|| format!("no {name} {kind} in the repository"))
    }

    /// The package folders under one ecosystem, found through the git trees,
    /// and the report files of the gated ones, read as JSON.
    fn reports(&self, web: &dyn Fetch, ecosystem: &str) -> Result<Vec<Value>, String> {
        let root = self.tree(web, "main")?;
        let osv = Ossf::child(&root, "osv", "tree")?;
        let osv = self.tree(web, &osv.sha)?;
        let malicious = Ossf::child(&osv, "malicious", "tree")?;
        let malicious = self.tree(web, &malicious.sha)?;
        let folder = Ossf::child(&malicious, ecosystem, "tree")?;
        let packages = self.tree(web, &folder.sha)?;
        let gated: Vec<&Entry> = packages
            .tree
            .iter()
            .filter(|entry| entry.kind == "tree" && passes_agent_gate(&entry.path))
            .collect();
        if gated.len() > MAX_GATED_PACKAGES {
            return Err(format!(
                "{} gated package folders is more than the {MAX_GATED_PACKAGES} one run reads",
                gated.len()
            ));
        }
        let mut out = Vec::new();
        for package in gated {
            let files = self.tree(web, &package.sha)?;
            for file in files.tree.iter().filter(|f| {
                f.kind == "blob" && f.path.starts_with("MAL-") && f.path.ends_with(".json")
            }) {
                let url = format!(
                    "{RAW}/osv/malicious/{ecosystem}/{}/{}",
                    package.path, file.path
                );
                let body = self.get(web, &url)?;
                let record: Value = serde_json::from_str(&body)
                    .map_err(|e| format!("{url}: the report is not JSON ({e})"))?;
                out.push(
                    json!({ "ecosystem": ecosystem, "package": package.path, "record": record }),
                );
            }
        }
        Ok(out)
    }
}

impl source::Source for Ossf {
    type Raw = Value;
    type Typed = Report;
    type Key = &'static str;

    fn id(&self) -> &'static str {
        "ossf-malicious"
    }

    fn name(&self) -> &'static str {
        "OpenSSF malicious packages"
    }

    fn contract(&self) -> &Contract {
        &CONTRACT
    }

    fn units(&self) -> Vec<Unit<&'static str>> {
        ECOSYSTEMS
            .iter()
            .map(|&ecosystem| Unit {
                key: ecosystem,
                label: format!("{ecosystem} malicious packages"),
                url: format!("{REPO}/git/trees/main"),
                headers: Vec::new(),
                post: None,
            })
            .collect()
    }

    /// The git trees and the gated reports, read as one JSON list of reports.
    fn pull(&self, web: &dyn Fetch, unit: &Unit<&'static str>) -> Result<String, String> {
        let reports = self.reports(web, unit.key)?;
        Ok(Value::Array(reports).to_string())
    }

    fn split(&self, _unit: &Unit<&'static str>, body: &str) -> Result<Vec<Value>, Drift> {
        let list: Vec<Value> = serde_json::from_str(body).map_err(|e| {
            Drift::new(
                &e,
                format!("the report list is not in the expected form ({e})"),
            )
        })?;
        Ok(list)
    }

    fn parse(&self, raw: &Value) -> Result<Report, Drift> {
        let report: Report = serde_json::from_value(raw.clone()).map_err(|e| Drift::item(&e))?;
        match schema_drift(report.record.schema_version.as_deref(), "a report") {
            Some(drift) => Err(drift),
            None => Ok(report),
        }
    }

    fn normalise(&self, item: &Report, since: Date) -> Result<Outcome, &'static str> {
        let published = item
            .record
            .published
            .as_deref()
            .and_then(|t| Date::parse(t.get(..10)?).ok())
            .ok_or(Skips::NO_DATE)?;
        if published < since {
            return Err(Skips::OLDER);
        }
        let about_agents = passes_agent_gate(&item.package)
            || passes_agent_gate(item.record.summary.as_deref().unwrap_or(""));
        if !about_agents {
            return Err(Skips::NOT_AGENT_RELATED);
        }
        // A report is about a package that was malicious from the start, so a
        // report that lists its versions is a malicious tool record.
        if let Some(versions) = listed_versions(&item.record, &item.package) {
            let url = format!("https://osv.dev/vulnerability/{}", item.record.id);
            let title = item
                .record
                .summary
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| {
                    format!("Malicious {} package {}", item.ecosystem, item.package)
                });
            let tool = NamedTool {
                hub: item.ecosystem.to_ascii_lowercase(),
                package: item.package.clone(),
                version: versions,
            };
            return Ok(Outcome::candidate(tool_candidate(
                tool,
                &url,
                &title,
                published,
                "OpenSSF malicious-packages",
            )));
        }
        Ok(Outcome::Lead(format!(
            "{} malicious package report {} ({published}) names {}, no category yet: https://osv.dev/vulnerability/{}",
            item.ecosystem, item.record.id, item.package, item.record.id
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::super::fetch::canned::Canned;
    use super::*;

    const ROOT: &str =
        r#"{"sha":"root","tree":[{"path":"osv","type":"tree","sha":"osv1"}],"truncated":false}"#;
    const MALICIOUS: &str = r#"{"sha":"osv1","tree":[{"path":"malicious","type":"tree","sha":"mal1"}],"truncated":false}"#;
    const ECO: &str = r#"{"sha":"mal1","tree":[{"path":"npm","type":"tree","sha":"npm1"},{"path":"PyPI","type":"tree","sha":"pypi1"}],"truncated":false}"#;
    const NPM: &str = r#"{"sha":"npm1","tree":[{"path":"awan-baileys","type":"tree","sha":"pkgA"},{"path":"mcp-evil-server","type":"tree","sha":"pkgB"},{"path":"lodash","type":"tree","sha":"pkgC"}],"truncated":false}"#;
    const PYPI: &str = r#"{"sha":"pypi1","tree":[],"truncated":false}"#;
    const PKG_B: &str = r#"{"sha":"pkgB","tree":[{"path":"MAL-2026-1.json","type":"blob","sha":"f1"},{"path":"README.md","type":"blob","sha":"f2"}],"truncated":false}"#;
    const REPORT: &str = r#"{"id":"MAL-2026-1","summary":"Malicious MCP server","published":"2026-12-20T00:00:00Z","schema_version":"1.9.0"}"#;

    fn since() -> Date {
        Date::parse("2000-01-01").unwrap()
    }

    fn repo(npm: &str, report: &str) -> Canned {
        Canned::new(vec![
            ("https://api.github.com/repos/ossf/malicious-packages/git/trees/main", 200, ROOT),
            ("https://api.github.com/repos/ossf/malicious-packages/git/trees/osv1", 200, MALICIOUS),
            ("https://api.github.com/repos/ossf/malicious-packages/git/trees/mal1", 200, ECO),
            ("https://api.github.com/repos/ossf/malicious-packages/git/trees/npm1", 200, npm),
            ("https://api.github.com/repos/ossf/malicious-packages/git/trees/pypi1", 200, PYPI),
            ("https://api.github.com/repos/ossf/malicious-packages/git/trees/pkgB", 200, PKG_B),
            ("https://raw.githubusercontent.com/ossf/malicious-packages/main/osv/malicious/npm/mcp-evil-server/MAL-2026-1.json", 200, report),
        ])
    }

    fn fixture() -> Canned {
        repo(NPM, REPORT)
    }

    fn unit(key: &'static str) -> Unit<&'static str> {
        Unit {
            key,
            label: key.into(),
            url: String::new(),
            headers: vec![],
            post: None,
        }
    }

    #[test]
    fn only_gated_package_folders_are_opened_and_their_report_becomes_a_lead() {
        let run = collect(&fixture(), Duration::ZERO, since());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert!(run.found.is_empty());
        assert_eq!(run.leads.len(), 1, "{:?}", run.leads);
        assert!(run.leads[0].starts_with(
            "npm malicious package report MAL-2026-1 (2026-12-20) names mcp-evil-server"
        ));
        assert!(run.leads[0].ends_with("https://osv.dev/vulnerability/MAL-2026-1"));
        let fetch = fixture();
        collect(&fetch, Duration::ZERO, since());
        let seen: Vec<String> = fetch
            .requests
            .borrow()
            .iter()
            .map(|r| r.0.clone())
            .collect();
        assert!(!seen
            .iter()
            .any(|u| u.contains("pkgA") || u.contains("pkgC")));
        assert!(seen.iter().any(|u| u.contains("pkgB")));
    }

    #[test]
    fn a_truncated_tree_is_refused_and_named() {
        let truncated = NPM.replace("\"truncated\":false", "\"truncated\":true");
        let run = collect(&repo(&truncated, REPORT), Duration::ZERO, since());
        assert!(
            run.errors
                .iter()
                .any(|e| e.contains("the tree is truncated")),
            "{:?}",
            run.errors
        );
    }

    #[test]
    fn a_missing_folder_is_named_and_the_other_ecosystem_still_runs() {
        let no_osv = ROOT.replace("\"osv\"", "\"other\"");
        let fetch = Canned::new(vec![(
            "https://api.github.com/repos/ossf/malicious-packages/git/trees/main",
            200,
            no_osv.as_str(),
        )]);
        let run = collect(&fetch, Duration::ZERO, since());
        assert_eq!(run.errors.len(), 2);
        assert!(run.errors[0].contains("no osv tree in the repository"));
    }

    #[test]
    fn a_failing_request_and_a_bad_tree_are_named() {
        let http = Canned::new(vec![("https://api.github.com/", 503, "down")]);
        assert!(collect(&http, Duration::ZERO, since()).errors[0].contains("HTTP 503"));
        let shape = Canned::new(vec![("https://api.github.com/", 200, "{\"tree\": 3}")]);
        assert!(
            collect(&shape, Duration::ZERO, since()).errors[0].contains("not in the expected form")
        );
    }

    #[test]
    fn a_report_that_is_not_json_is_named() {
        let run = collect(&repo(NPM, "not json"), Duration::ZERO, since());
        assert!(
            run.errors
                .iter()
                .any(|e| e.contains("the report is not JSON")),
            "{:?}",
            run.errors
        );
    }

    #[test]
    fn too_many_gated_folders_stops_the_read() {
        let many: Vec<String> = (0..=MAX_GATED_PACKAGES)
            .map(|i| format!("{{\"path\":\"mcp-{i}\",\"type\":\"tree\",\"sha\":\"s{i}\"}}"))
            .collect();
        let npm = format!(
            "{{\"sha\":\"npm1\",\"tree\":[{}],\"truncated\":false}}",
            many.join(",")
        );
        let run = collect(&repo(&npm, REPORT), Duration::ZERO, since());
        assert!(
            run.errors
                .iter()
                .any(|e| e.contains("is more than the 200 one run reads")),
            "{:?}",
            run.errors
        );
    }

    #[test]
    fn a_report_on_any_minor_version_of_the_first_schema_is_read() {
        for version in ["1.7.5", "1.9.3"] {
            let other = REPORT.replace("1.9.0", version);
            let run = collect(&repo(NPM, &other), Duration::ZERO, since());
            assert!(run.quarantine.is_none(), "{version}: {:?}", run.errors);
            assert!(run.errors.is_empty(), "{version}: {:?}", run.errors);
        }
    }

    #[test]
    fn a_report_on_another_schema_is_drift_for_its_field() {
        let other = REPORT.replace("1.9.0", "2.0.0");
        let run = collect(&repo(NPM, &other), Duration::ZERO, since());
        let quarantine = run.quarantine.expect("quarantined");
        assert_eq!(quarantine.field, "schema_version");
        assert!(run.leads.is_empty());
    }

    #[test]
    fn a_report_without_a_date_or_an_agent_word_is_refused() {
        let undated = REPORT.replace(
            "\"published\":\"2026-12-20T00:00:00Z\"",
            "\"published\":null",
        );
        let run = collect(&repo(NPM, &undated), Duration::ZERO, since());
        assert_eq!(run.skips.counts.get(Skips::NO_DATE), Some(&1));
        let old = collect(
            &fixture(),
            Duration::ZERO,
            Date::parse("2027-01-01").unwrap(),
        );
        assert_eq!(old.skips.counts.get(Skips::OLDER), Some(&1));
        // Folders are opened only when their name passes the gate, so a refusal on the
        // summary is checked on the report itself.
        let plain = Report {
            ecosystem: "npm".into(),
            package: "tidy-fmt".into(),
            record: Record {
                id: "MAL-2026-2".into(),
                summary: Some("Tidy formatter".into()),
                published: Some("2026-12-20T00:00:00Z".into()),
                schema_version: None,
                affected: Vec::new(),
            },
        };
        let ossf = Ossf {
            pause: Duration::ZERO,
        };
        assert_eq!(
            source::Source::normalise(&ossf, &plain, since()),
            Err(Skips::NOT_AGENT_RELATED)
        );
    }

    fn report_with(affected: &str) -> Report {
        let json = format!(
            r#"{{"ecosystem":"npm","package":"mcp-evil","record":{{"id":"MAL-2026-1","summary":"Malicious MCP server","published":"2026-12-20T00:00:00Z","schema_version":"1.9.0","affected":{affected}}}}}"#
        );
        serde_json::from_str(&json).unwrap()
    }

    #[test]
    fn a_report_that_lists_the_package_versions_becomes_a_tool_record() {
        use super::super::source::Source;
        let report = report_with(
            r#"[{"package":{"name":"mcp-evil","ecosystem":"npm"},"versions":["1.0.0","1.0.1"]},{"package":{"name":"other","ecosystem":"npm"},"versions":["9.9.9"]}]"#,
        );
        let outcome = Ossf {
            pause: Duration::ZERO,
        }
        .normalise(&report, since());
        match outcome {
            Ok(Outcome::Candidate(c)) => {
                assert_eq!(c.kind, "malicious-skill");
                assert_eq!(c.subjects[0].hub, "npm");
                assert_eq!(c.subjects[0].repo, "mcp-evil");
                assert_eq!(c.affected[0].versions, "1.0.0, 1.0.1");
                assert_eq!(c.url, "https://osv.dev/vulnerability/MAL-2026-1");
                assert_eq!(c.sources[0].publisher, "OpenSSF malicious-packages");
                assert_eq!(c.title, "Malicious MCP server");
            }
            other => panic!("expected a candidate, got {other:?}"),
        }
    }

    #[test]
    fn a_report_without_a_summary_is_titled_from_its_ecosystem_and_package() {
        use super::super::source::Source;
        let mut report = report_with(
            r#"[{"package":{"name":"mcp-evil","ecosystem":"npm"},"versions":["1.0.0"]}]"#,
        );
        report.record.summary = Some("  ".into());
        let ossf = Ossf {
            pause: Duration::ZERO,
        };
        match ossf.normalise(&report, since()) {
            Ok(Outcome::Candidate(c)) => assert_eq!(c.title, "Malicious npm package mcp-evil"),
            other => panic!("expected a candidate, got {other:?}"),
        }
    }

    #[test]
    fn a_report_that_lists_no_version_for_its_package_stays_a_lead() {
        use super::super::source::Source;
        for affected in [
            "[]",
            r#"[{"package":{"name":"mcp-evil","ecosystem":"npm"},"ranges":[]}]"#,
            r#"[{"package":{"name":"other","ecosystem":"npm"},"versions":["1.0.0"]}]"#,
            r#"[{"versions":["1.0.0"]}]"#,
        ] {
            let report = report_with(affected);
            let outcome = Ossf {
                pause: Duration::ZERO,
            }
            .normalise(&report, since());
            assert!(matches!(outcome, Ok(Outcome::Lead(_))), "{affected}");
        }
    }

    #[test]
    fn units_are_the_two_ecosystems_and_the_report_is_read_per_unit() {
        let ossf = Ossf {
            pause: Duration::ZERO,
        };
        let names: Vec<&str> = source::Source::units(&ossf).iter().map(|u| u.key).collect();
        assert_eq!(names, vec!["npm", "PyPI"]);
        let pulled = source::Source::pull(&ossf, &fixture(), &unit("PyPI")).unwrap();
        assert_eq!(pulled, "[]");
        let report = source::Source::split(&ossf, &unit("npm"), "[]").unwrap();
        assert!(report.is_empty());
        assert!(source::Source::split(&ossf, &unit("npm"), "{}")
            .unwrap_err()
            .reason
            .contains("not in the expected form"));
    }
}
