//! Release notes of the two model scanners, picklescan and fickling. A release
//! that names an advisory is reported as a lead. No record is written from it
//! yet, because no category covers a scanner bypass: the taxonomy has no
//! scanner category, and the collector does not invent one.

use serde::Deserialize;

use super::fetch::{expect_ok, Fetch};
use super::{Skips, SourceRun};
use crate::date::Date;

/// The releases read: (project, GitHub owner, repository).
pub const PROJECTS: &[(&str, &str, &str)] = &[
    ("picklescan", "mmaitre314", "picklescan"),
    ("fickling", "trailofbits", "fickling"),
];

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    published_at: Option<String>,
    body: Option<String>,
}

/// Reads each project's releases and lists those that name an advisory.
pub fn collect(fetch: &dyn Fetch, since: Date) -> SourceRun {
    let mut run = SourceRun::new("scanner releases");
    for (project, owner, repo) in PROJECTS {
        let url = format!("https://api.github.com/repos/{owner}/{repo}/releases?per_page=30");
        let headers = [("Accept", "application/vnd.github+json".to_string())];
        let body = match fetch
            .get(&url, &headers)
            .and_then(|reply| expect_ok(&url, reply))
        {
            Ok(body) => body,
            Err(reason) => {
                run.errors.push(format!("{project} releases: {reason}"));
                continue;
            }
        };
        let releases: Vec<Release> = match serde_json::from_str(&body) {
            Ok(list) => list,
            Err(e) => {
                run.errors.push(format!(
                    "{project} releases: not in the expected form ({e})"
                ));
                continue;
            }
        };
        run.fetched += releases.len();
        for release in &releases {
            let published = release
                .published_at
                .as_deref()
                .and_then(|t| Date::parse(t.get(..10)?).ok());
            match published {
                None => run.skips.add(Skips::NO_DATE),
                Some(day) if day < since => run.skips.add(Skips::OLDER),
                Some(day) => {
                    let text = release.body.as_deref().unwrap_or("");
                    if text.contains("CVE-") || text.contains("GHSA-") {
                        run.leads.push(format!(
                            "{project} {} ({day}) names an advisory, no category yet: {}",
                            release.tag_name, release.html_url
                        ));
                    } else {
                        run.skips.add(Skips::NO_ADVISORY);
                    }
                }
            }
        }
    }
    run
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
        assert_eq!(run.errors.len(), 2);
    }
}
