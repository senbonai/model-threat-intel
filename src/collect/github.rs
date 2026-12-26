//! GitHub security advisories, read per repository and per package ecosystem.
//! Only the summary, identifiers, dates, severity, versions and the links to
//! commits or pull requests are used. The advisory description is never copied,
//! because it can hold exploit detail.

use serde::Deserialize;

use super::candidate::{
    grade, is_reproducible_reference, one_line, runtime_categories, runtime_layer, severity_word,
    Candidate, RUNTIME,
};
use super::fetch::Fetch;
use super::source::{self, run_source, Contract, Drift, Outcome, Unit};
use super::{Skips, SourceRun};
use crate::date::Date;
use crate::record::{Affected, Source};
use crate::validate::valid_advisory_id;

const API: &str = "https://api.github.com";

/// Where advisories are read from: a project's own repository, or a package
/// ecosystem (the advisories that name that package).
#[derive(Debug, Clone, Copy)]
pub enum Scope {
    Repo(&'static str, &'static str),
    Package(&'static str, &'static str),
}

/// The projects and packages the collector watches.
pub const SCOPES: &[Scope] = &[
    Scope::Repo("ggml-org", "llama.cpp"),
    Scope::Repo("vllm-project", "vllm"),
    Scope::Repo("huggingface", "transformers"),
    Scope::Repo("huggingface", "safetensors"),
    Scope::Package("pip", "transformers"),
    Scope::Package("pip", "vllm"),
    Scope::Package("pip", "gguf"),
    Scope::Package("pip", "safetensors"),
    Scope::Package("go", "github.com/ollama/ollama"),
];

impl Scope {
    fn url(self) -> String {
        match self {
            Scope::Repo(owner, repo) => {
                format!(
                    "{API}/repos/{owner}/{repo}/security-advisories?state=published&per_page=100"
                )
            }
            Scope::Package(ecosystem, name) => {
                format!("{API}/advisories?ecosystem={ecosystem}&affects={name}&per_page=100")
            }
        }
    }

    fn label(self) -> String {
        match self {
            Scope::Repo(owner, repo) => format!("repository {owner}/{repo}"),
            Scope::Package(ecosystem, name) => format!("{ecosystem} package {name}"),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Advisory {
    ghsa_id: String,
    cve_id: Option<String>,
    html_url: String,
    summary: String,
    severity: Option<String>,
    published_at: Option<String>,
    withdrawn_at: Option<String>,
    references: Option<Vec<String>>,
    vulnerabilities: Option<Vec<Vulnerability>>,
}

#[derive(Debug, Deserialize)]
struct Vulnerability {
    package: Option<Package>,
    vulnerable_version_range: Option<String>,
    first_patched_version: Option<String>,
    patched_versions: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Package {
    name: String,
}

/// The GitHub advisory adapter. The token, when there is one, goes on every request.
pub struct GitHub<'a> {
    pub token: Option<&'a str>,
}

const CONTRACT: Contract = Contract {
    shape: "a JSON list of advisories, each with ghsa_id, html_url and summary",
};

impl source::Source for GitHub<'_> {
    type Raw = (Scope, serde_json::Value);
    type Typed = (Scope, Advisory);
    type Key = Scope;

    fn id(&self) -> &'static str {
        "ghsa"
    }

    fn name(&self) -> &'static str {
        "GitHub security advisories"
    }

    fn contract(&self) -> &Contract {
        &CONTRACT
    }

    fn units(&self) -> Vec<Unit<Scope>> {
        let mut headers = vec![
            ("Accept", "application/vnd.github+json".to_string()),
            ("X-GitHub-Api-Version", "2022-11-28".to_string()),
        ];
        if let Some(token) = self.token {
            headers.push(("Authorization", format!("Bearer {token}")));
        }
        SCOPES
            .iter()
            .map(|scope| Unit {
                key: *scope,
                label: scope.label(),
                url: scope.url(),
                headers: headers.clone(),
                post: None,
            })
            .collect()
    }

    fn split(&self, unit: &Unit<Scope>, body: &str) -> Result<Vec<Self::Raw>, Drift> {
        let list: Vec<serde_json::Value> = serde_json::from_str(body).map_err(|e| {
            Drift::new(
                &e,
                format!("the advisory list is not in the expected form ({e})"),
            )
        })?;
        Ok(list.into_iter().map(|item| (unit.key, item)).collect())
    }

    fn parse(&self, raw: &Self::Raw) -> Result<Self::Typed, Drift> {
        let advisory: Advisory =
            serde_json::from_value(raw.1.clone()).map_err(|e| Drift::item(&e))?;
        Ok((raw.0, advisory))
    }

    fn normalise(&self, item: &Self::Typed, since: Date) -> Result<Outcome, &'static str> {
        candidate(&item.1, item.0, since).map(Outcome::candidate)
    }
}

/// Reads every scope. A failing scope is recorded and the others still run.
pub fn collect(fetch: &dyn Fetch, token: Option<&str>, since: Date) -> SourceRun {
    run_source(&GitHub { token }, fetch, since)
}

/// Turns one advisory into a candidate, or says why it is skipped.
fn candidate(advisory: &Advisory, scope: Scope, since: Date) -> Result<Candidate, &'static str> {
    if advisory.withdrawn_at.is_some() {
        return Err(Skips::WITHDRAWN);
    }
    let published = advisory
        .published_at
        .as_deref()
        .and_then(|t| Date::parse(t.get(..10)?).ok())
        .ok_or(Skips::NO_DATE)?;
    if published < since {
        return Err(Skips::OLDER);
    }
    let severity = advisory
        .severity
        .as_deref()
        .ok_or(Skips::NO_SEVERITY)
        .and_then(|s| severity_word(s).ok_or(Skips::NO_SEVERITY))?;
    let vulnerabilities = advisory.vulnerabilities.as_deref().unwrap_or(&[]);
    if vulnerabilities.is_empty() {
        return Err(Skips::NO_PRODUCT);
    }
    let categories = runtime_categories(&advisory.summary);
    if categories.is_empty() {
        return Err(Skips::NO_CATEGORY);
    }

    let mut affected = Vec::new();
    for vulnerability in vulnerabilities {
        let product = vulnerability
            .package
            .as_ref()
            .map(|p| p.name.clone())
            .unwrap_or_else(|| scope_name(scope));
        let mut ids: Vec<String> = Vec::new();
        if let Some(cve) = advisory
            .cve_id
            .as_deref()
            .filter(|id| valid_advisory_id(id))
        {
            ids.push(cve.to_string());
        }
        if valid_advisory_id(&advisory.ghsa_id) {
            ids.push(advisory.ghsa_id.clone());
        }
        if ids.is_empty() {
            return Err(Skips::NO_IDENTIFIER);
        }
        affected.push(Affected {
            product,
            versions: vulnerability
                .vulnerable_version_range
                .clone()
                .unwrap_or_default(),
            fixed: vulnerability
                .first_patched_version
                .clone()
                .or_else(|| vulnerability.patched_versions.clone())
                .unwrap_or_default(),
            ids,
        });
    }

    let detail: Vec<String> = advisory
        .references
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .filter(|r| is_reproducible_reference(r))
        .cloned()
        .collect();
    let reproducible = !detail.is_empty();
    let confidence = grade(true, reproducible);
    let mut sources = vec![Source {
        url: advisory.html_url.clone(),
        publisher: "GitHub Security Advisories".into(),
        published,
        primary: true,
        analyst: None,
    }];
    for url in detail {
        sources.push(Source {
            url,
            publisher: "GitHub".into(),
            published,
            primary: false,
            analyst: None,
        });
    }
    let summary = one_line(&advisory.summary, 2000);
    let mut advisory_ids = vec![advisory.ghsa_id.clone()];
    if let Some(cve) = &advisory.cve_id {
        advisory_ids.push(cve.clone());
    }
    let layer = affected
        .first()
        .map(|a| runtime_layer(&a.product))
        .unwrap_or("other")
        .to_string();

    Ok(Candidate {
        kind: RUNTIME,
        url: advisory.html_url.clone(),
        title: one_line(&advisory.summary, 200),
        date: published,
        categories: categories.iter().map(|c| c.to_string()).collect(),
        layer,
        severity: severity.to_string(),
        confidence,
        poc: false,
        disputed: advisory.summary.to_ascii_lowercase().contains("disputed"),
        subjects: vec![],
        affected,
        sources,
        summary,
        advisory_ids,
        defaulted: vec!["poc".into(), "real_harm".into()],
    })
}

fn scope_name(scope: Scope) -> String {
    match scope {
        Scope::Repo(_, repo) => repo.to_string(),
        Scope::Package(_, name) => name.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::fetch::canned::Canned;
    use super::*;

    const LLAMA: &str = include_str!("../../tests/fixtures/collect/gh-llama-repo.json");
    const TRANSFORMERS_PIP: &str =
        include_str!("../../tests/fixtures/collect/gh-transformers-pip.json");
    const OLLAMA_GO: &str = include_str!("../../tests/fixtures/collect/gh-ollama-go.json");
    const VLLM_PIP: &str = include_str!("../../tests/fixtures/collect/gh-vllm-pip.json");

    fn since() -> Date {
        Date::parse("2000-01-01").unwrap()
    }

    /// Every scope answered from the recorded fixtures, the rest empty.
    fn all_scopes() -> Canned {
        Canned::new(vec![
            (
                "https://api.github.com/repos/ggml-org/llama.cpp/",
                200,
                LLAMA,
            ),
            ("https://api.github.com/repos/vllm-project/vllm/", 200, "[]"),
            (
                "https://api.github.com/repos/huggingface/transformers/",
                200,
                "[]",
            ),
            (
                "https://api.github.com/repos/huggingface/safetensors/",
                200,
                "[]",
            ),
            (
                "https://api.github.com/advisories?ecosystem=pip&affects=transformers",
                200,
                TRANSFORMERS_PIP,
            ),
            (
                "https://api.github.com/advisories?ecosystem=pip&affects=vllm",
                200,
                VLLM_PIP,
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
                "https://api.github.com/advisories?ecosystem=go&affects=github.com/ollama/ollama",
                200,
                OLLAMA_GO,
            ),
        ])
    }

    #[test]
    fn reads_every_scope_and_finds_candidates() {
        let run = collect(&all_scopes(), None, since());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert_eq!(run.fetched, 3 + 5 + 5 + 5);
        assert!(!run.found.is_empty());
        for c in &run.found {
            assert_eq!(c.kind, RUNTIME);
            assert!(matches!(c.confidence, 'A' | 'B' | 'C'));
            assert!(!c.categories.is_empty());
            assert!(c.sources[0].primary);
            assert!(c.advisory_ids[0].starts_with("GHSA-"));
        }
    }

    #[test]
    fn the_repository_scope_uses_repo_urls_and_the_package_scope_uses_affects() {
        let fetch = all_scopes();
        collect(&fetch, None, since());
        let urls: Vec<String> = fetch
            .requests
            .borrow()
            .iter()
            .map(|r| r.0.clone())
            .collect();
        assert!(urls
            .iter()
            .any(|u| u.contains("/repos/ggml-org/llama.cpp/security-advisories")));
        assert!(urls
            .iter()
            .any(|u| u.contains("ecosystem=go&affects=github.com/ollama/ollama")));
    }

    #[test]
    fn a_token_is_sent_as_a_bearer_header_and_never_in_the_url() {
        let fetch = all_scopes();
        collect(&fetch, Some("secret-value"), since());
        for (url, headers) in fetch.requests.borrow().iter() {
            assert!(!url.contains("secret-value"));
            assert!(headers.contains(&"Authorization".to_string()));
        }
    }

    #[test]
    fn a_grade_a_needs_a_commit_or_pull_reference() {
        let run = collect(&all_scopes(), None, since());
        let with_detail = run.found.iter().filter(|c| c.sources.len() > 1).count();
        let a = run.found.iter().filter(|c| c.confidence == 'A').count();
        assert_eq!(a, with_detail);
        assert!(run.found.iter().any(|c| c.confidence == 'A'));
        assert!(run.found.iter().any(|c| c.confidence == 'B'));
    }

    #[test]
    fn the_description_is_never_copied() {
        let fixture = include_str!("../../tests/fixtures/collect/gh-llama-repo.json");
        assert!(!fixture.contains("\"description\""));
        let run = collect(&all_scopes(), None, since());
        assert!(run.found.iter().all(|c| !c.summary.contains("```")));
    }

    #[test]
    fn an_old_advisory_is_skipped_as_older_than_the_window() {
        let run = collect(&all_scopes(), None, Date::parse("2099-01-01").unwrap());
        assert!(run.found.is_empty());
        assert!(run.skips.total() > 0);
        assert!(run.skips.counts.contains_key(Skips::OLDER));
    }

    #[test]
    fn one_failing_scope_is_named_and_the_rest_still_run() {
        let fetch = all_scopes().with_error(Canned::failing(
            "https://api.github.com/advisories?ecosystem=pip&affects=vllm",
            "timed out",
        ));
        let run = collect(&fetch, None, since());
        assert_eq!(run.errors.len(), 1);
        assert!(
            run.errors[0].contains("pip package vllm"),
            "{:?}",
            run.errors
        );
        assert!(run.errors[0].contains("timed out"));
        assert!(!run.found.is_empty());
    }

    #[test]
    fn a_non_json_list_is_named_as_a_failure() {
        let fetch = Canned::new(vec![("https://api.github.com/", 200, "<html>nope</html>")]);
        let run = collect(&fetch, None, since());
        assert!(run
            .errors
            .iter()
            .all(|e| e.contains("not in the expected form")));
        assert_eq!(
            run.errors.len(),
            1,
            "the first contract break stops the source"
        );
        assert_eq!(run.quarantine.expect("quarantined").source, "ghsa");
    }

    #[test]
    fn an_http_error_is_named_as_a_failure() {
        let fetch = Canned::new(vec![("https://api.github.com/", 503, "down")]);
        let run = collect(&fetch, None, since());
        assert!(run.errors[0].contains("HTTP 503"));
    }

    fn one(json: &str) -> Result<Candidate, &'static str> {
        let list: Vec<Advisory> = serde_json::from_str(json).unwrap();
        candidate(&list[0], Scope::Repo("o", "r"), since())
    }

    fn base(extra: &str) -> String {
        format!(
            r#"[{{"ghsa_id":"GHSA-aaaa-bbbb-cccc","cve_id":"CVE-2026-0001","html_url":"https://github.com/o/r/security/advisories/GHSA-aaaa-bbbb-cccc","summary":"Remote code execution in the server","severity":"high","published_at":"2026-03-01T00:00:00Z","withdrawn_at":null,"references":[],"vulnerabilities":[{{"package":{{"name":"ollama"}},"vulnerable_version_range":"< 1.0","first_patched_version":"1.0"}}]{extra}}}]"#
        )
    }

    #[test]
    fn a_plain_advisory_becomes_a_grade_b_candidate() {
        let c = one(&base("")).unwrap();
        assert_eq!(c.confidence, 'B');
        assert_eq!(c.severity, "high");
        assert_eq!(c.categories, vec!["MT-RUNNER-EXEC".to_string()]);
        assert_eq!(c.layer, "runner");
        assert_eq!(
            c.affected[0].ids,
            vec![
                "CVE-2026-0001".to_string(),
                "GHSA-aaaa-bbbb-cccc".to_string()
            ]
        );
        assert_eq!(c.affected[0].fixed, "1.0");
        assert_eq!(c.date.to_string(), "2026-03-01");
        assert_eq!(
            c.defaulted,
            vec!["poc".to_string(), "real_harm".to_string()]
        );
    }

    #[test]
    fn skip_reasons_are_given_for_each_refusal() {
        let withdrawn = base("").replace(
            "\"withdrawn_at\":null",
            "\"withdrawn_at\":\"2026-03-02T00:00:00Z\"",
        );
        assert_eq!(one(&withdrawn).unwrap_err(), Skips::WITHDRAWN);
        let no_date = base("").replace(
            "\"published_at\":\"2026-03-01T00:00:00Z\"",
            "\"published_at\":null",
        );
        assert_eq!(one(&no_date).unwrap_err(), Skips::NO_DATE);
        let no_severity = base("").replace("\"severity\":\"high\"", "\"severity\":null");
        assert_eq!(one(&no_severity).unwrap_err(), Skips::NO_SEVERITY);
        let odd_severity = base("").replace("\"severity\":\"high\"", "\"severity\":\"weird\"");
        assert_eq!(one(&odd_severity).unwrap_err(), Skips::NO_SEVERITY);
        let no_product =
            base("").replace("\"vulnerabilities\":[{", "\"vulnerabilities\":[],\"x\":[{");
        assert_eq!(one(&no_product).unwrap_err(), Skips::NO_PRODUCT);
        let no_category =
            base("").replace("Remote code execution in the server", "A tidy refactor");
        assert_eq!(one(&no_category).unwrap_err(), Skips::NO_CATEGORY);
        let no_identifier = base("")
            .replace("\"cve_id\":\"CVE-2026-0001\"", "\"cve_id\":null")
            .replace(
                "\"ghsa_id\":\"GHSA-aaaa-bbbb-cccc\"",
                "\"ghsa_id\":\"GHSA-bad\"",
            );
        assert_eq!(one(&no_identifier).unwrap_err(), Skips::NO_IDENTIFIER);
        assert!(one(&base("")).is_ok());
    }

    #[test]
    fn a_commit_reference_makes_it_grade_a() {
        let json = base("").replace(
            "\"references\":[]",
            "\"references\":[\"https://github.com/o/r/commit/abc123\"]",
        );
        let c = one(&json).unwrap();
        assert_eq!(c.confidence, 'A');
        assert_eq!(c.sources.len(), 2);
        assert!(!c.sources[1].primary);
    }

    #[test]
    fn a_disputed_summary_is_flagged() {
        let c = one(&base("").replace(
            "Remote code execution in the server",
            "Remote code execution, disputed by the vendor",
        ))
        .unwrap();
        assert!(c.disputed);
    }

    #[test]
    fn a_vulnerability_without_a_package_uses_the_scope_name() {
        let json = base("").replace("\"package\":{\"name\":\"ollama\"}", "\"package\":null");
        let c = one(&json).unwrap();
        assert_eq!(c.affected[0].product, "r");
    }

    #[test]
    fn patched_versions_stand_in_for_the_first_patch_when_absent() {
        let json = base("").replace(
            "\"first_patched_version\":\"1.0\"",
            "\"patched_versions\":\">= 1.0\"",
        );
        assert_eq!(one(&json).unwrap().affected[0].fixed, ">= 1.0");
        let none = base("").replace(",\"first_patched_version\":\"1.0\"", "");
        assert_eq!(one(&none).unwrap().affected[0].fixed, "");
    }

    #[test]
    fn a_cve_that_fails_the_shape_check_is_left_out() {
        let json = base("").replace("\"CVE-2026-0001\"", "\"CVE-bad\"");
        assert_eq!(
            one(&json).unwrap().affected[0].ids,
            vec!["GHSA-aaaa-bbbb-cccc".to_string()]
        );
    }

    #[test]
    fn scope_names_and_urls_are_built() {
        assert_eq!(scope_name(Scope::Repo("a", "b")), "b");
        assert_eq!(scope_name(Scope::Package("pip", "c")), "c");
        assert!(Scope::Package("pip", "x").label().contains("pip package x"));
        assert!(Scope::Repo("a", "b").label().contains("repository a/b"));
    }

    #[test]
    fn a_scope_that_is_not_a_list_quarantines_the_source() {
        let fetch = Canned::new(vec![(
            "https://api.github.com/",
            200,
            "{\"ghsa_id\":\"x\"}",
        )]);
        let run = collect(&fetch, None, since());
        assert!(run.errors[0].contains("the advisory list is not in the expected form"));
        assert!(run
            .quarantine
            .expect("quarantined")
            .field
            .starts_with("invalid type"));
        assert_eq!(run.errors.len(), 1);
        assert!(run.found.is_empty());
    }

    #[test]
    fn an_advisory_without_its_ghsa_id_is_drift_and_quarantines() {
        let list = include_str!("../../tests/fixtures/collect/gh-llama-repo.json")
            .replace("\"ghsa_id\"", "\"ghsa_ident\"");
        let fetch = Canned::new(vec![("https://api.github.com/", 200, list.as_str())]);
        let run = collect(&fetch, Some("t0ken"), since());
        let quarantine = run.quarantine.expect("quarantined");
        assert_eq!(quarantine.field, "ghsa_id");
        let sent = &fetch.requests.borrow()[0].1;
        assert!(sent.iter().any(|h| h == "Authorization"));
    }
}
