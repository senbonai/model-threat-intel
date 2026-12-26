//! Release notes of the two model scanners, picklescan and fickling. A release
//! that names an advisory is reported as a lead. No record is written from it
//! yet, because no category covers a scanner bypass: the taxonomy has no
//! scanner category, and the collector does not invent one.

use serde::Deserialize;

use super::fetch::Fetch;
use super::source::{self, run_source, Contract, Drift, Outcome, Unit};
use super::{Skips, SourceRun};
use crate::date::Date;

/// The releases read: (project, GitHub owner, repository).
pub const PROJECTS: &[(&str, &str, &str)] = &[
    ("picklescan", "mmaitre314", "picklescan"),
    ("fickling", "trailofbits", "fickling"),
];

#[derive(Debug, Deserialize)]
pub struct Release {
    tag_name: String,
    html_url: String,
    published_at: Option<String>,
    body: Option<String>,
}

/// Reads each project's releases and lists those that name an advisory.
pub fn collect(fetch: &dyn Fetch, since: Date) -> SourceRun {
    run_source(&Releases, fetch, since)
}

/// The scanner release adapter: one release list per project.
pub struct Releases;

const CONTRACT: Contract = Contract {
    shape: "a JSON list of releases, each with tag_name and html_url",
};

impl source::Source for Releases {
    type Raw = (&'static str, serde_json::Value);
    type Typed = (&'static str, Release);
    type Key = (&'static str, &'static str, &'static str);

    fn id(&self) -> &'static str {
        "scanner-releases"
    }

    fn name(&self) -> &'static str {
        "scanner releases"
    }

    fn contract(&self) -> &Contract {
        &CONTRACT
    }

    fn units(&self) -> Vec<Unit<(&'static str, &'static str, &'static str)>> {
        PROJECTS
            .iter()
            .map(|&(project, owner, repo)| Unit {
                key: (project, owner, repo),
                label: format!("{project} releases"),
                url: format!("https://api.github.com/repos/{owner}/{repo}/releases?per_page=30"),
                headers: vec![("Accept", "application/vnd.github+json".to_string())],
                post: None,
            })
            .collect()
    }

    fn split(&self, unit: &Unit<Self::Key>, body: &str) -> Result<Vec<Self::Raw>, Drift> {
        let list: Vec<serde_json::Value> = serde_json::from_str(body)
            .map_err(|e| Drift::new(&e, format!("not in the expected form ({e})")))?;
        let project = unit.key.0;
        Ok(list.into_iter().map(|release| (project, release)).collect())
    }

    fn parse(&self, raw: &Self::Raw) -> Result<Self::Typed, Drift> {
        let release: Release =
            serde_json::from_value(raw.1.clone()).map_err(|e| Drift::item(&e))?;
        Ok((raw.0, release))
    }

    fn normalise(&self, item: &Self::Typed, since: Date) -> Result<Outcome, &'static str> {
        let (project, release) = item;
        let published = release
            .published_at
            .as_deref()
            .and_then(|t| Date::parse(t.get(..10)?).ok())
            .ok_or(Skips::NO_DATE)?;
        if published < since {
            return Err(Skips::OLDER);
        }
        let text = release.body.as_deref().unwrap_or("");
        if text.contains("CVE-") || text.contains("GHSA-") {
            Ok(Outcome::Lead(format!(
                "{project} {} ({published}) names an advisory, no category yet: {}",
                release.tag_name, release.html_url
            )))
        } else {
            Err(Skips::NO_ADVISORY)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::fetch::canned::Canned;
    use super::*;

    const PICKLE: &str = include_str!("../../tests/fixtures/collect/picklescan-releases.json");
    const FICKLING: &str = include_str!("../../tests/fixtures/collect/fickling-releases.json");

    fn since() -> Date {
        Date::parse("2000-01-01").unwrap()
    }

    fn fixtures() -> Canned {
        Canned::new(vec![
            (
                "https://api.github.com/repos/mmaitre314/picklescan/",
                200,
                PICKLE,
            ),
            (
                "https://api.github.com/repos/trailofbits/fickling/",
                200,
                FICKLING,
            ),
        ])
    }

    #[test]
    fn advisory_naming_releases_are_leads_not_records() {
        let run = collect(&fixtures(), since());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert!(run.found.is_empty());
        assert_eq!(run.fetched, 6);
        assert!(run.leads.iter().all(|l| l.contains("no category yet")));
        assert!(run.leads.iter().any(|l| l.starts_with("picklescan v1.0.4")));
        assert!(run.leads.iter().any(|l| l.starts_with("fickling")));
    }

    #[test]
    fn releases_outside_the_window_are_skipped() {
        let run = collect(&fixtures(), Date::parse("2099-01-01").unwrap());
        assert!(run.leads.is_empty());
        assert_eq!(run.skips.counts.get(Skips::OLDER), Some(&6));
    }

    #[test]
    fn a_release_without_an_advisory_or_a_date_is_skipped_with_a_reason() {
        let body = r#"[{"tag_name":"v1","html_url":"u","published_at":null,"body":null},
                       {"tag_name":"v2","html_url":"u","published_at":"2026-02-02T00:00:00Z","body":"just fixes"}]"#;
        let fetch = Canned::new(vec![("https://api.github.com/", 200, body)]);
        let run = collect(&fetch, since());
        assert!(run.leads.is_empty());
        assert_eq!(run.skips.counts.get(Skips::NO_DATE), Some(&2));
        assert_eq!(run.skips.counts.get(Skips::NO_ADVISORY), Some(&2));
    }

    #[test]
    fn a_failing_or_malformed_project_is_named() {
        let fetch = Canned::new(vec![(
            "https://api.github.com/repos/mmaitre314/",
            404,
            "gone",
        )])
        .with_error(Canned::failing(
            "https://api.github.com/repos/trailofbits/",
            "reset",
        ));
        let run = collect(&fetch, since());
        assert!(run.errors[0].contains("HTTP 404"));
        assert!(run.errors[1].contains("reset"));
        let bad = Canned::new(vec![(
            "https://api.github.com/",
            200,
            "{\"not\":\"a list\"}",
        )]);
        let run = collect(&bad, since());
        assert!(run.errors[0].contains("not in the expected form"));
        assert_eq!(
            run.errors.len(),
            1,
            "the first contract break stops the source"
        );
        let quarantine = run.quarantine.expect("quarantined");
        assert_eq!(quarantine.source, "scanner-releases");
        assert!(run.found.is_empty() && run.leads.is_empty());

        let no_tag =
            r#"[{"html_url":"u","published_at":"2026-02-02T00:00:00Z","body":"CVE-2026-1"}]"#;
        let item_drift = Canned::new(vec![("https://api.github.com/", 200, no_tag)]);
        let run = collect(&item_drift, since());
        let quarantine = run.quarantine.expect("quarantined");
        assert_eq!(quarantine.field, "tag_name");
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
        assert!(run.errors[0].contains("tag_name"), "{:?}", run.errors);
    }
}
