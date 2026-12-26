//! The OSV database, queried for the same packages as the GitHub adapter.
//! OSV is an aggregator, so its candidates are second-hand (grade C) and
//! carry the warning line. Malicious-package records (MAL-) belong to another
//! source and are not read here.

use serde::Deserialize;
use serde_json::{json, Value};

use super::candidate::{
    grade, one_line, runtime_categories, runtime_layer, severity_word, Candidate, RUNTIME,
};
use super::fetch::Fetch;
use super::source::{self, run_source, Contract, Drift, Outcome, Unit};
use super::{Skips, SourceRun};
use crate::date::Date;
use crate::record::{Affected, Source};
use crate::validate::valid_advisory_id;

const QUERY_URL: &str = "https://api.osv.dev/v1/query";
/// The major version of the OSV schema the answers are read in. Minor versions are backwards
/// compatible, so any 1.x is read; another major version is a drift.
pub const OSV_SCHEMA_MAJOR: &str = "1";

/// The drift for a record whose schema has another major version. A record that names no
/// version is read.
pub fn schema_drift(version: Option<&str>, what: &str) -> Option<Drift> {
    let version = version?;
    if version.split('.').next() == Some(OSV_SCHEMA_MAJOR) {
        return None;
    }
    Some(Drift {
        field: "schema_version".into(),
        reason: format!(
            "{what} is schema {version}; only major version {OSV_SCHEMA_MAJOR} is read"
        ),
    })
}

/// The packages to ask OSV about: (ecosystem as OSV names it, package name).
pub const PACKAGES: &[(&str, &str)] = &[
    ("PyPI", "transformers"),
    ("PyPI", "vllm"),
    ("PyPI", "gguf"),
    ("PyPI", "safetensors"),
    ("Go", "github.com/ollama/ollama"),
    ("npm", "@modelcontextprotocol/sdk"),
    ("PyPI", "mcp"),
    ("PyPI", "fastmcp"),
];

#[derive(Debug, Deserialize)]
pub struct Vuln {
    id: String,
    schema_version: Option<String>,
    summary: Option<String>,
    aliases: Option<Vec<String>>,
    published: Option<String>,
    withdrawn: Option<String>,
    database_specific: Option<Value>,
}

/// Reads each package. A failing package is recorded and the rest still run.
pub fn collect(fetch: &dyn Fetch, since: Date) -> SourceRun {
    run_source(&Osv, fetch, since)
}

/// The OSV adapter: one query per package.
pub struct Osv;

const CONTRACT: Contract = Contract {
    shape: "a JSON object whose vulns field is a list of advisories, each with an id",
};

#[derive(Debug, Deserialize)]
struct Response {
    vulns: Option<Vec<serde_json::Value>>,
}

impl source::Source for Osv {
    type Raw = (&'static str, serde_json::Value);
    type Typed = (&'static str, Vuln);
    type Key = (&'static str, &'static str);

    fn id(&self) -> &'static str {
        "osv"
    }

    fn name(&self) -> &'static str {
        "OSV"
    }

    fn contract(&self) -> &Contract {
        &CONTRACT
    }

    fn units(&self) -> Vec<Unit<(&'static str, &'static str)>> {
        PACKAGES
            .iter()
            .map(|&(ecosystem, name)| Unit {
                key: (ecosystem, name),
                label: format!("{ecosystem} package {name}"),
                url: QUERY_URL.to_string(),
                headers: Vec::new(),
                post: Some(
                    json!({ "package": { "name": name, "ecosystem": ecosystem } }).to_string(),
                ),
            })
            .collect()
    }

    fn split(&self, unit: &Unit<Self::Key>, body: &str) -> Result<Vec<Self::Raw>, Drift> {
        let parsed: Response = serde_json::from_str(body)
            .map_err(|e| Drift::new(&e, format!("the answer is not in the expected form ({e})")))?;
        let product = unit.key.1;
        Ok(parsed
            .vulns
            .unwrap_or_default()
            .into_iter()
            .map(|vuln| (product, vuln))
            .collect())
    }

    fn parse(&self, raw: &Self::Raw) -> Result<Self::Typed, Drift> {
        let vuln: Vuln = serde_json::from_value(raw.1.clone()).map_err(|e| Drift::item(&e))?;
        match schema_drift(vuln.schema_version.as_deref(), "a record") {
            Some(drift) => Err(drift),
            None => Ok((raw.0, vuln)),
        }
    }

    fn normalise(&self, item: &Self::Typed, since: Date) -> Result<Outcome, &'static str> {
        candidate(&item.1, item.0, since).map(Outcome::candidate)
    }
}

fn candidate(vuln: &Vuln, product: &str, since: Date) -> Result<Candidate, &'static str> {
    if vuln.id.starts_with("MAL-") {
        return Err(Skips::MALICIOUS_PACKAGE);
    }
    if vuln.withdrawn.is_some() {
        return Err(Skips::WITHDRAWN);
    }
    let published = vuln
        .published
        .as_deref()
        .and_then(|t| Date::parse(t.get(..10)?).ok())
        .ok_or(Skips::NO_DATE)?;
    if published < since {
        return Err(Skips::OLDER);
    }
    let severity = vuln
        .database_specific
        .as_ref()
        .and_then(|d| d.get("severity"))
        .and_then(Value::as_str)
        .and_then(severity_word)
        .ok_or(Skips::NO_SEVERITY)?;
    let summary = vuln.summary.clone().unwrap_or_default();
    let categories = runtime_categories(&summary);
    if categories.is_empty() {
        return Err(Skips::NO_CATEGORY);
    }
    let mut ids: Vec<String> = Vec::new();
    for id in
        std::iter::once(vuln.id.as_str()).chain(vuln.aliases.iter().flatten().map(String::as_str))
    {
        if valid_advisory_id(id) && !ids.iter().any(|known| known == id) {
            ids.push(id.to_string());
        }
    }
    if ids.is_empty() {
        return Err(Skips::NO_IDENTIFIER);
    }
    let url = format!("https://osv.dev/vulnerability/{}", vuln.id);
    let summary_text = one_line(&summary, 2000);
    Ok(Candidate {
        kind: RUNTIME,
        url: url.clone(),
        title: one_line(&summary, 200),
        date: published,
        categories: categories.iter().map(|c| c.to_string()).collect(),
        layer: runtime_layer(product).to_string(),
        severity: severity.to_string(),
        confidence: grade(false, false),
        poc: false,
        disputed: summary.to_ascii_lowercase().contains("disputed"),
        subjects: vec![],
        affected: vec![Affected {
            product: product.to_string(),
            versions: String::new(),
            fixed: String::new(),
            ids: ids.clone(),
        }],
        sources: vec![Source {
            url,
            publisher: "OSV".into(),
            published,
            primary: false,
            analyst: None,
        }],
        summary: summary_text,
        advisory_ids: ids,
        defaulted: vec!["poc".into(), "real_harm".into()],
    })
}

#[cfg(test)]
mod tests {
    use super::super::fetch::canned::Canned;
    use super::*;

    const TRANSFORMERS: &str = include_str!("../../tests/fixtures/collect/osv-transformers.json");
    const OLLAMA: &str = include_str!("../../tests/fixtures/collect/osv-ollama.json");

    fn since() -> Date {
        Date::parse("2000-01-01").unwrap()
    }

    fn fixtures() -> Canned {
        Canned::new(vec![
            ("https://api.osv.dev/", 200, TRANSFORMERS),
            ("https://api.osv.dev/", 200, TRANSFORMERS),
            ("https://api.osv.dev/", 200, TRANSFORMERS),
            ("https://api.osv.dev/", 200, TRANSFORMERS),
            ("https://api.osv.dev/", 200, OLLAMA),
        ])
    }

    fn vuln(json: &str) -> Vuln {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn reads_every_package_and_marks_each_candidate_second_hand() {
        let run = collect(&fixtures(), since());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert_eq!(run.fetched, 3 * PACKAGES.len());
        assert!(!run.found.is_empty());
        for c in &run.found {
            assert_eq!(c.confidence, 'C');
            assert!(!c.sources[0].primary);
            assert!(
                c.advisory_ids[0].starts_with("GHSA-") || c.advisory_ids[0].starts_with("CVE-")
            );
        }
    }

    #[test]
    fn a_package_error_is_named_and_the_rest_run() {
        let fetch = Canned::new(vec![("https://api.osv.dev/", 200, OLLAMA)])
            .with_error(Canned::failing("https://api.osv.dev/", "connection reset"));
        let run = collect(&fetch, since());
        assert_eq!(run.errors.len(), PACKAGES.len());
        assert!(run.errors[0].contains("connection reset"));
        assert!(run.errors[0].contains("PyPI package transformers"));
    }

    #[test]
    fn a_bad_status_or_shape_is_named() {
        let http = Canned::new(vec![("https://api.osv.dev/", 500, "oops")]);
        assert!(collect(&http, since()).errors[0].contains("HTTP 500"));
        let shape = Canned::new(vec![("https://api.osv.dev/", 200, "{\"vulns\": 3}")]);
        let run = collect(&shape, since());
        assert!(run.errors[0].contains("not in the expected form"));
        let empty = Canned::new(vec![("https://api.osv.dev/", 200, "{}")]);
        assert_eq!(collect(&empty, since()).fetched, 0);
    }

    /// One advisory answered for every package, on the given schema version.
    fn answering(version: &str) -> String {
        format!(
            r#"{{"vulns":[{{"id":"GHSA-aaaa-bbbb-cccc","schema_version":"{version}","summary":"Remote code execution","published":"2026-03-01T00:00:00Z","database_specific":{{"severity":"HIGH"}}}}]}}"#
        )
    }

    #[test]
    fn any_minor_version_of_the_first_schema_is_read() {
        for version in ["1.7.5", "1.9.0", "1.9.3"] {
            let body = answering(version);
            let run = collect(
                &Canned::new(vec![("https://api.osv.dev/", 200, &body)]),
                since(),
            );
            assert!(run.quarantine.is_none(), "{version}: {:?}", run.errors);
            assert!(run.errors.is_empty(), "{version}: {:?}", run.errors);
            assert!(!run.found.is_empty(), "{version}");
        }
    }

    #[test]
    fn another_major_schema_version_is_drift_with_its_reason() {
        let body = answering("2.0.0");
        let run = collect(
            &Canned::new(vec![("https://api.osv.dev/", 200, &body)]),
            since(),
        );
        let quarantine = run.quarantine.expect("quarantined");
        assert_eq!(quarantine.field, "schema_version");
        assert!(run.found.is_empty());
        assert!(
            run.errors
                .iter()
                .any(|e| e.contains("a record is schema 2.0.0; only major version 1 is read")),
            "{:?}",
            run.errors
        );
    }

    #[test]
    fn a_version_is_judged_by_its_major_number_alone() {
        assert!(schema_drift(None, "a record").is_none());
        assert!(schema_drift(Some("1"), "a record").is_none());
        assert!(schema_drift(Some("11.0.0"), "a record").is_some());
        assert!(schema_drift(Some(""), "a record").is_some());
    }

    #[test]
    fn a_malicious_package_record_is_left_to_its_own_source() {
        let v = vuln(r#"{"id":"MAL-2026-1","published":"2026-03-01T00:00:00Z"}"#);
        assert_eq!(
            candidate(&v, "x", since()).unwrap_err(),
            Skips::MALICIOUS_PACKAGE
        );
    }

    #[test]
    fn each_refusal_has_its_reason() {
        let good = r#"{"id":"GHSA-aaaa-bbbb-cccc","summary":"Remote code execution","aliases":[],"published":"2026-03-01T00:00:00Z","database_specific":{"severity":"HIGH"}}"#;
        assert!(candidate(&vuln(good), "x", since()).is_ok());
        let withdrawn = good.replace(
            "\"aliases\"",
            "\"withdrawn\":\"2026-03-02T00:00:00Z\",\"aliases\"",
        );
        assert_eq!(
            candidate(&vuln(&withdrawn), "x", since()).unwrap_err(),
            Skips::WITHDRAWN
        );
        let no_date = good.replace("2026-03-01T00:00:00Z", "soon");
        assert_eq!(
            candidate(&vuln(&no_date), "x", since()).unwrap_err(),
            Skips::NO_DATE
        );
        let old = candidate(&vuln(good), "x", Date::parse("2027-01-01").unwrap());
        assert_eq!(old.unwrap_err(), Skips::OLDER);
        let no_sev = good.replace("\"HIGH\"", "\"ABSENT\"");
        assert_eq!(
            candidate(&vuln(&no_sev), "x", since()).unwrap_err(),
            Skips::NO_SEVERITY
        );
        let no_cat = good.replace("Remote code execution", "Tidy refactor");
        assert_eq!(
            candidate(&vuln(&no_cat), "x", since()).unwrap_err(),
            Skips::NO_CATEGORY
        );
        let no_id = good.replace("GHSA-aaaa-bbbb-cccc", "PYSEC-1");
        assert_eq!(
            candidate(&vuln(&no_id), "x", since()).unwrap_err(),
            Skips::NO_IDENTIFIER
        );
    }

    #[test]
    fn a_missing_severity_block_is_a_refusal_not_a_guess() {
        let v = vuln(
            r#"{"id":"GHSA-aaaa-bbbb-cccc","summary":"Remote code execution","published":"2026-03-01T00:00:00Z"}"#,
        );
        assert_eq!(candidate(&v, "x", since()).unwrap_err(), Skips::NO_SEVERITY);
    }

    #[test]
    fn a_vulnerability_without_an_id_is_drift_and_quarantines() {
        let fetch = Canned::new(vec![(
            "https://api.osv.dev/",
            200,
            "{\"vulns\":[{\"summary\":\"Remote code execution\"}]}",
        )]);
        let run = collect(&fetch, since());
        assert!(run.quarantine.is_some());
        assert_eq!(run.quarantine.expect("quarantined").field, "id");
        assert!(run.found.is_empty());
    }

    #[test]
    fn aliases_add_ids_once_and_keep_only_valid_ones() {
        let v = vuln(
            r#"{"id":"GHSA-aaaa-bbbb-cccc","summary":"Remote code execution","aliases":["CVE-2026-0001","PYSEC-9","CVE-2026-0001"],"published":"2026-03-01T00:00:00Z","database_specific":{"severity":"moderate"}}"#,
        );
        let c = candidate(&v, "pkg", since()).unwrap();
        assert_eq!(
            c.advisory_ids,
            vec![
                "GHSA-aaaa-bbbb-cccc".to_string(),
                "CVE-2026-0001".to_string()
            ]
        );
        assert_eq!(c.severity, "medium");
        assert_eq!(c.affected[0].product, "pkg");
    }
}
