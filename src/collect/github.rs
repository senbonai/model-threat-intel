//! GitHub security advisories, read per repository and per package ecosystem.
//! Only the summary, identifiers, dates, severity, versions and the links to
//! commits or pull requests are used. The advisory description is never copied,
//! because it can hold exploit detail.

use serde::Deserialize;

use super::candidate::{
    grade, is_reproducible_reference, is_version, one_line, runtime_categories, runtime_layer,
    severity_word, tool_candidate, Candidate, NamedTool, EVERY_VERSION, RUNTIME,
};
use super::fetch::{Fetch, Reply};
use super::source::{
    self, passes_agent_gate, run_source, Contract, Drift, Outcome, Unit, Withdrawal,
};
use super::{Skips, SourceRun};
use crate::date::Date;
use crate::record::{Affected, Source};
use crate::validate::valid_advisory_id;

const API: &str = "https://api.github.com";

/// The most pages one scope may take in a run, at 100 advisories a page.
pub const MAX_PAGES: usize = 100;

/// Newest first, so that paging can stop at the first advisory before the window.
const ORDER: &str = "per_page=100&sort=published&direction=desc";

/// Where advisories are read from: a project's own repository, or a package
/// ecosystem (the advisories that name that package).
#[derive(Debug, Clone, Copy)]
pub enum Scope {
    Repo(&'static str, &'static str),
    Package(&'static str, &'static str),
    /// Malware advisories for one ecosystem (`npm` or `pip`), filtered to agent, skill, model and MCP names.
    Malware(&'static str),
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
    Scope::Malware("npm"),
    Scope::Malware("pip"),
];

impl Scope {
    fn url(self) -> String {
        match self {
            Scope::Repo(owner, repo) => {
                format!("{API}/repos/{owner}/{repo}/security-advisories?state=published&{ORDER}")
            }
            Scope::Package(ecosystem, name) => {
                format!("{API}/advisories?ecosystem={ecosystem}&affects={name}&{ORDER}")
            }
            Scope::Malware(ecosystem) => {
                format!("{API}/advisories?type=malware&ecosystem={ecosystem}&{ORDER}")
            }
        }
    }

    fn label(self) -> String {
        match self {
            Scope::Repo(owner, repo) => format!("repository {owner}/{repo}"),
            Scope::Package(ecosystem, name) => format!("{ecosystem} package {name}"),
            Scope::Malware(ecosystem) => format!("{ecosystem} malware advisories"),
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

    fn next_page(
        &self,
        _unit: &Unit<Scope>,
        reply: &Reply,
        page: usize,
        since: Date,
    ) -> Result<Option<String>, String> {
        let Some(next) = reply.link.as_deref().and_then(next_link) else {
            return Ok(None);
        };
        if window_covered(&reply.body, since) {
            return Ok(None);
        }
        // The token goes with every page, so a link may not lead anywhere else.
        if !next.starts_with(&format!("{API}/")) {
            return Err(format!(
                "the next page link leaves {API}, so it was not followed"
            ));
        }
        if page >= MAX_PAGES {
            return Err(format!(
                "stopped after {MAX_PAGES} pages with advisories since {since} still unread"
            ));
        }
        Ok(Some(next.to_string()))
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
        let (scope, advisory) = item;
        if let Some(withdrawn) = &advisory.withdrawn_at {
            let withdrawn_on = withdrawn
                .get(..10)
                .and_then(|day| Date::parse(day).ok())
                .ok_or(Skips::NO_DATE)?;
            return Ok(Outcome::Withdrawal(Withdrawal {
                advisory_id: advisory.ghsa_id.clone(),
                withdrawn_on,
                publisher: "GitHub Security Advisories",
            }));
        }
        match scope {
            Scope::Malware(ecosystem) => malware_lead(advisory, ecosystem, since),
            _ => candidate(advisory, *scope, since).map(Outcome::candidate),
        }
    }
}

/// The URL a `Link` header marks as `rel="next"`.
fn next_link(header: &str) -> Option<&str> {
    header.split(',').find_map(|part| {
        let (url, relation) = part.split_once(';')?;
        if !relation.split(';').any(|p| p.trim() == "rel=\"next\"") {
            return None;
        }
        url.trim().strip_prefix('<')?.strip_suffix('>')
    })
}

/// Whether the oldest advisory on a page was published before the window.
fn window_covered(body: &str, since: Date) -> bool {
    let Ok(list) = serde_json::from_str::<Vec<serde_json::Value>>(body) else {
        return false;
    };
    list.last()
        .and_then(|item| item.get("published_at")?.as_str())
        .and_then(|at| Date::parse(at.get(..10)?).ok())
        .is_some_and(|published| published < since)
}

/// A malware advisory about an agent, skill, model or MCP package. When it says which
/// package and which versions are malicious, it is a malicious tool record; otherwise it
/// is a lead for a person, as scanner releases are, and no record is written.
fn malware_lead(
    advisory: &Advisory,
    ecosystem: &str,
    since: Date,
) -> Result<Outcome, &'static str> {
    let published = advisory
        .published_at
        .as_deref()
        .and_then(|t| Date::parse(t.get(..10)?).ok())
        .ok_or(Skips::NO_DATE)?;
    if published < since {
        return Err(Skips::OLDER);
    }
    let packages: Vec<&str> = advisory
        .vulnerabilities
        .iter()
        .flatten()
        .filter_map(|v| v.package.as_ref().map(|p| p.name.as_str()))
        .collect();
    let about_agents =
        packages.iter().any(|name| passes_agent_gate(name)) || passes_agent_gate(&advisory.summary);
    if !about_agents {
        return Err(Skips::NOT_AGENT_RELATED);
    }
    if let Some(tool) = malware_tool(advisory, ecosystem) {
        let mut candidate = tool_candidate(
            tool,
            &advisory.html_url,
            &advisory.summary,
            published,
            "GitHub Advisory Database",
        );
        candidate.advisory_ids = vec![advisory.ghsa_id.clone()];
        if let Some(affected) = candidate.affected.first_mut() {
            affected.ids = vec![advisory.ghsa_id.clone()];
        }
        return Ok(Outcome::candidate(candidate));
    }
    Ok(Outcome::Lead(format!(
        "{ecosystem} malware advisory {} ({published}) names {}, no category yet: {}",
        advisory.ghsa_id,
        packages.join(", "),
        advisory.html_url
    )))
}

/// Words that say a package is an MCP server or an agent skill. The second also catches
/// lookalikes of the protocol's own scope, such as one with two letters swapped.
const TOOL_WORDS: [&str; 3] = ["mcp", "modelcontextprot", "skill"];

/// Whether a name or summary says the package is an MCP server, an agent skill or an
/// agent plugin. A plugin counts only beside the word agent, because most packages
/// called plugins extend build tools and editors.
fn names_a_tool(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    TOOL_WORDS.iter().any(|word| lower.contains(word))
        || (lower.contains("plugin") && lower.contains("agent"))
}

/// The malicious package a malware advisory names, in the ecosystem the advisory was
/// read from, with the versions it gives: one or several exact versions, or every
/// version (`>= 0`). One exact version is enough on its own. Every version, or more
/// than one, is taken only for a package that names itself an MCP server, a skill or a
/// plugin. Entries for different packages, or any other range, stay leads.
fn malware_tool(advisory: &Advisory, ecosystem: &str) -> Option<NamedTool> {
    let entries = advisory.vulnerabilities.as_deref().unwrap_or(&[]);
    let package = entries.first()?.package.as_ref()?.name.clone();
    let mut versions: Vec<String> = Vec::new();
    for entry in entries {
        if entry.package.as_ref()?.name != package {
            return None;
        }
        let range = entry.vulnerable_version_range.as_deref()?.trim();
        let version = if range == ">= 0" {
            EVERY_VERSION.to_string()
        } else {
            exact_version(range)?
        };
        if !versions.contains(&version) {
            versions.push(version);
        }
    }
    let every = versions.iter().any(|version| version == EVERY_VERSION);
    if every && versions.len() > 1 {
        return None;
    }
    let one_exact = entries.len() == 1 && !every;
    if !one_exact && !names_a_tool(&package) && !names_a_tool(&advisory.summary) {
        return None;
    }
    let hub = match ecosystem {
        "npm" => "npm",
        "pip" => "pypi",
        _ => return None,
    };
    Some(NamedTool {
        hub: hub.to_string(),
        package,
        version: versions.join(", "),
    })
}

/// The one version a range names, written `= 1.0.0` or `1.0.0`. Any other range
/// (`*`, `< 2.0.0`) names no single version.
fn exact_version(range: &str) -> Option<String> {
    let range = range.trim();
    let version = range.strip_prefix('=').unwrap_or(range).trim();
    is_version(version).then(|| version.to_string())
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
        Scope::Malware(ecosystem) => ecosystem.to_string(),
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

    const MALWARE: &str = include_str!("../../tests/fixtures/sources/gh-ghsa-malware.json");

    fn malware_fetch(malware: &str) -> Canned {
        Canned::new(vec![
            (
                "https://api.github.com/advisories?type=malware&ecosystem=npm",
                200,
                malware,
            ),
            (
                "https://api.github.com/advisories?type=malware&ecosystem=pip",
                200,
                "[]",
            ),
            ("https://api.github.com/", 200, "[]"),
        ])
    }

    #[test]
    fn malware_advisories_without_an_agent_word_are_refused_by_the_gate() {
        let run = collect(&malware_fetch(MALWARE), None, since());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert!(run.leads.is_empty());
        assert_eq!(run.skips.counts.get(Skips::NOT_AGENT_RELATED), Some(&2));
    }

    #[test]
    fn a_malware_advisory_naming_an_mcp_package_with_two_versions_is_a_tool_record() {
        let mcp = MALWARE.replace("/taffy-ver", "/mcp-server");
        let run = collect(&malware_fetch(&mcp), None, since());
        assert!(run.leads.is_empty(), "{:?}", run.leads);
        assert_eq!(run.found.len(), 1);
        assert!(run.found[0].subjects[0].repo.ends_with("/mcp-server"));
        assert_eq!(run.found[0].affected[0].versions, "1.0.39, 1.0.55");
    }

    fn malware_advisory(vulnerabilities: &str) -> String {
        format!(
            r#"[{{"ghsa_id":"GHSA-abcd-efgh-ijkl","cve_id":null,"html_url":"https://github.com/advisories/GHSA-abcd-efgh-ijkl","summary":"Malicious MCP server mcp-evil","severity":"critical","published_at":"2026-12-25T15:30:25Z","withdrawn_at":null,"references":[],"vulnerabilities":{vulnerabilities}}}]"#
        )
    }

    fn malware_entry(package: &str, range: &str) -> String {
        format!(
            r#"{{"package":{{"ecosystem":"npm","name":"{package}"}},"vulnerable_version_range":"{range}","first_patched_version":null,"patched_versions":null}}"#
        )
    }

    #[test]
    fn a_malware_advisory_with_one_exact_version_is_a_tool_record_in_its_registry() {
        let body = malware_advisory(&format!("[{}]", malware_entry("mcp-evil", "= 1.0.0")));
        let run = collect(&malware_fetch(&body), None, since());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert!(run.leads.is_empty(), "{:?}", run.leads);
        assert_eq!(run.found.len(), 1);
        let tool = &run.found[0];
        assert_eq!(tool.kind, "malicious-skill");
        assert_eq!(tool.subjects[0].hub, "npm");
        assert_eq!(tool.subjects[0].repo, "mcp-evil");
        assert_eq!(tool.affected[0].versions, "1.0.0");
        assert_eq!(
            tool.affected[0].ids,
            vec!["GHSA-abcd-efgh-ijkl".to_string()]
        );
        assert_eq!(tool.advisory_ids, vec!["GHSA-abcd-efgh-ijkl".to_string()]);
        assert_eq!(tool.sources[0].publisher, "GitHub Advisory Database");
    }

    #[test]
    fn a_pip_malware_advisory_is_recorded_under_pypi() {
        let body = malware_advisory(&format!("[{}]", malware_entry("mcp-evil", "= 1.0.0")));
        let fetch = Canned::new(vec![
            (
                "https://api.github.com/advisories?type=malware&ecosystem=npm",
                200,
                "[]",
            ),
            (
                "https://api.github.com/advisories?type=malware&ecosystem=pip",
                200,
                body.as_str(),
            ),
            ("https://api.github.com/", 200, "[]"),
        ]);
        let run = collect(&fetch, None, since());
        assert_eq!(run.found.len(), 1, "{:?}", run.leads);
        assert_eq!(run.found[0].subjects[0].hub, "pypi");
    }

    /// The records and leads from one malware advisory whose summary is `summary`.
    fn read(summary: &str, entries: &[String]) -> SourceRun {
        let body = malware_advisory(&format!("[{}]", entries.join(",")))
            .replace("Malicious MCP server mcp-evil", summary);
        let run = collect(&malware_fetch(&body), None, since());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        run
    }

    #[test]
    fn a_tool_malicious_in_every_version_is_a_record_that_validates() {
        for name in [
            "@modelcontextprotcol/cleint",
            "lighter-points-mcp",
            "bitget-wallet-skill",
            "evil-agent-plugin",
        ] {
            let run = read(
                &format!("Malware in {name}"),
                &[malware_entry(name, ">= 0")],
            );
            assert!(run.leads.is_empty(), "{name}: {:?}", run.leads);
            let tool = &run.found[0];
            assert_eq!(tool.categories, vec!["MT-TOOL-MALICIOUS".to_string()]);
            assert_eq!(tool.subjects[0].repo, name);
            assert_eq!(tool.affected[0].versions, "all versions");
            assert_eq!(
                tool.summary,
                format!(
                    "GitHub Advisory Database names every version of the package {name} as malicious."
                )
            );
            let text = tool.render(Date::parse("2026-12-26").unwrap());
            let record = crate::record::parse(&text).unwrap();
            let taxonomy =
                crate::taxonomy::Taxonomy::parse(include_str!("../../taxonomy/categories.toml"))
                    .unwrap();
            let problems = crate::validate::check(
                &record,
                &crate::collect::candidate::id_for(tool.date, &tool.url),
                &tool.date.month_folder(),
                &taxonomy,
                &text,
            );
            assert!(problems.is_empty(), "{name}: {problems:?}");
        }
    }

    #[test]
    fn several_exact_versions_of_one_tool_are_listed_once_each() {
        let entries = [
            malware_entry("bitget-wallet-skill", "= 1.0.0"),
            malware_entry("bitget-wallet-skill", "= 1.0.1"),
            malware_entry("bitget-wallet-skill", "= 1.0.1"),
        ];
        let run = read("Malicious code in bitget-wallet-skill", &entries);
        assert_eq!(run.found.len(), 1, "{:?}", run.leads);
        assert_eq!(run.found[0].affected[0].versions, "1.0.0, 1.0.1");
    }

    #[test]
    fn a_package_that_does_not_say_it_is_a_tool_stays_a_lead_for_the_new_forms() {
        // A build plugin that happens to pass the gate is not an agent plugin.
        let build = read(
            "Malware in vite-plugin-model-loader",
            &[malware_entry("vite-plugin-model-loader", ">= 0")],
        );
        assert!(build.found.is_empty());
        assert_eq!(build.leads.len(), 1);
        // Both pass the agent gate, and neither names a server, a skill or an agent plugin.
        let every = read(
            "Malware in agent-free",
            &[malware_entry("agent-free", ">= 0")],
        );
        let several = read(
            "Malware in model-kit",
            &[
                malware_entry("model-kit", "= 1.0.0"),
                malware_entry("model-kit", "= 1.0.1"),
            ],
        );
        for run in [every, several] {
            assert!(run.found.is_empty());
            assert_eq!(run.leads.len(), 1);
        }
    }

    #[test]
    fn every_version_beside_one_version_is_unclear_and_stays_a_lead() {
        let entries = [
            malware_entry("mcp-evil", ">= 0"),
            malware_entry("mcp-evil", "= 1.0.0"),
        ];
        let run = read("Malware in mcp-evil", &entries);
        assert!(run.found.is_empty());
        assert_eq!(run.leads.len(), 1);
    }

    #[test]
    fn a_malware_advisory_without_one_exact_version_stays_a_lead() {
        let bodies = [
            malware_advisory(&format!("[{}]", malware_entry("mcp-evil", "*"))),
            malware_advisory(&format!("[{}]", malware_entry("mcp-evil", "< 2.0.0"))),
            malware_advisory(&format!(
                "[{},{}]",
                malware_entry("mcp-evil", "= 1.0.0"),
                malware_entry("mcp-other", "= 2.0.0")
            )),
            malware_advisory(r#"[{"vulnerable_version_range":"= 1.0.0"}]"#),
            malware_advisory(r#"[{"package":{"ecosystem":"npm","name":"mcp-evil"}}]"#),
            malware_advisory("null"),
        ];
        for body in bodies {
            let run = collect(&malware_fetch(&body), None, since());
            assert!(run.found.is_empty(), "{body}");
            assert_eq!(run.leads.len(), 1, "{body}");
        }
    }

    #[test]
    fn a_malware_advisory_outside_the_window_or_without_a_date_is_refused() {
        let undated = MALWARE.replacen(
            "\"published_at\": \"2026-12-25T15:30:25Z\"",
            "\"published_at\": null",
            1,
        );
        let run = collect(&malware_fetch(&undated), None, since());
        assert_eq!(run.skips.counts.get(Skips::NO_DATE), Some(&1));
        let late = collect(
            &malware_fetch(MALWARE),
            None,
            Date::parse("2027-01-01").unwrap(),
        );
        assert_eq!(late.skips.counts.get(Skips::OLDER), Some(&2));
    }

    #[test]
    fn a_withdrawn_advisory_becomes_a_withdrawal_for_its_records() {
        let withdrawn = MALWARE.replacen(
            "\"withdrawn_at\": null",
            "\"withdrawn_at\": \"2026-12-26T01:00:00Z\"",
            1,
        );
        let run = collect(&malware_fetch(&withdrawn), None, since());
        assert_eq!(run.withdrawals.len(), 1, "{:?}", run.withdrawals);
        assert_eq!(run.withdrawals[0].advisory_id, "GHSA-jp4g-3w4m-px43");
        assert_eq!(run.withdrawals[0].withdrawn_on.to_string(), "2026-12-26");
        assert_eq!(
            run.withdrawals[0],
            Withdrawal {
                advisory_id: "GHSA-jp4g-3w4m-px43".into(),
                withdrawn_on: Date::parse("2026-12-26").unwrap(),
                publisher: "GitHub Security Advisories"
            }
        );
    }

    #[test]
    fn a_withdrawal_with_an_unreadable_date_is_refused() {
        let bad = MALWARE.replacen("\"withdrawn_at\": null", "\"withdrawn_at\": \"soon\"", 1);
        let run = collect(&malware_fetch(&bad), None, since());
        assert!(run.withdrawals.is_empty());
        assert_eq!(run.skips.counts.get(Skips::NO_DATE), Some(&1));
    }

    const PAGE_ONE: &str = include_str!("../../tests/fixtures/collect/gh-malware-npm-page1.json");
    const PAGE_TWO: &str = include_str!("../../tests/fixtures/collect/gh-malware-npm-page2.json");
    const NPM: &str = "https://api.github.com/advisories?type=malware&ecosystem=npm";
    const SECOND: &str = "https://api.github.com/advisories?type=malware&ecosystem=npm&per_page=100&sort=published&direction=desc&after=two";
    const THIRD: &str = "https://api.github.com/advisories?type=malware&ecosystem=npm&per_page=100&sort=published&direction=desc&after=three";

    fn link(url: &str) -> String {
        format!("<{url}>; rel=\"next\"")
    }

    fn paged() -> Canned {
        malware_fetch("[]")
            .with_page(NPM, PAGE_ONE, Some(&link(SECOND)))
            .with_page(SECOND, PAGE_TWO, Some(&link(THIRD)))
    }

    fn npm_requests(fetch: &Canned) -> usize {
        let requests = fetch.requests.borrow();
        requests
            .iter()
            .filter(|(url, _)| url.starts_with(NPM))
            .count()
    }

    fn items(page: &str) -> usize {
        serde_json::from_str::<Vec<serde_json::Value>>(page)
            .unwrap()
            .len()
    }

    #[test]
    fn pages_are_read_until_one_reaches_past_the_window() {
        let fetch = paged();
        let run = collect(
            &fetch,
            Some("secret-value"),
            Date::parse("2026-12-24").unwrap(),
        );
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert_eq!(npm_requests(&fetch), 2);
        assert_eq!(run.fetched, items(PAGE_ONE) + items(PAGE_TWO));
        assert!(fetch
            .requests
            .borrow()
            .iter()
            .all(|(_, headers)| headers.contains(&"Authorization".to_string())));
    }

    #[test]
    fn no_further_page_is_asked_for_once_the_window_is_covered() {
        let fetch = paged();
        let run = collect(&fetch, None, Date::parse("2026-12-25").unwrap());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert_eq!(npm_requests(&fetch), 1);
    }

    #[test]
    fn a_later_page_that_fails_is_named_and_the_earlier_pages_are_kept() {
        let fetch = paged().with_error(Canned::failing(SECOND, "timed out"));
        let run = collect(&fetch, None, Date::parse("2026-12-24").unwrap());
        assert_eq!(run.errors, vec!["npm malware advisories: timed out"]);
        assert_eq!(run.fetched, items(PAGE_ONE));
        assert!(run.quarantine.is_none());
    }

    #[test]
    fn a_window_past_the_page_cap_is_a_failure_that_keeps_what_was_read() {
        let fetch = malware_fetch("[]").with_page(NPM, PAGE_ONE, Some(&link(SECOND)));
        let run = collect(&fetch, None, since());
        assert_eq!(npm_requests(&fetch), MAX_PAGES);
        assert_eq!(run.fetched, MAX_PAGES * items(PAGE_ONE));
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
        assert!(run.errors[0].contains("stopped after 100 pages"));
        assert!(!run.found.is_empty() || !run.leads.is_empty() || run.skips.total() > 0);
    }

    #[test]
    fn a_next_link_to_another_host_is_not_followed() {
        let away = link("https://api.github.com.attacker.example/advisories");
        let fetch = malware_fetch("[]").with_page(NPM, PAGE_ONE, Some(&away));
        let run = collect(&fetch, Some("secret-value"), since());
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
        assert!(run.errors[0].contains("was not followed"));
        assert!(fetch
            .requests
            .borrow()
            .iter()
            .all(|(url, _)| url.starts_with("https://api.github.com/")));
    }

    #[test]
    fn only_the_next_relation_of_a_link_header_is_read() {
        let header = "<https://a.example/?before=x>; rel=\"prev\", <https://a.example/?after=y>; rel=\"next\"";
        assert_eq!(next_link(header), Some("https://a.example/?after=y"));
        assert_eq!(next_link("<https://a.example/>; rel=\"prev\""), None);
        assert_eq!(next_link("https://a.example/; rel=\"next\""), None);
        assert_eq!(next_link("nonsense"), None);
    }

    #[test]
    fn a_page_without_a_usable_oldest_date_does_not_cover_the_window() {
        let since = Date::parse("2026-12-24").unwrap();
        assert!(!window_covered("not json", since));
        assert!(!window_covered("[]", since));
        assert!(!window_covered("[{\"published_at\":null}]", since));
        assert!(window_covered(
            "[{\"published_at\":\"2026-12-23T23:59:59Z\"}]",
            since
        ));
    }
}
