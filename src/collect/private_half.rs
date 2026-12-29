//! What the daily collection keeps out of the public archive: each new record's summary,
//! history and paid fields, written to the private store, and what the record's advisory gives.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::candidate::Candidate;
use super::fetch::{expect_ok, Fetch};
use crate::date::Date;
use crate::migrate::{self, Advisory};

/// The API address of the GitHub advisory a candidate cites, when it cites one.
pub fn advisory_api(c: &Candidate) -> Option<String> {
    let path = c.url.strip_prefix("https://github.com/");
    if let Some(path) = path {
        if let Some(id) = path.strip_prefix("advisories/GHSA-") {
            return Some(format!("https://api.github.com/advisories/GHSA-{id}"));
        }
        if let Some((repo, id)) = path.split_once("/security/advisories/") {
            return Some(format!(
                "https://api.github.com/repos/{repo}/security-advisories/{id}"
            ));
        }
    }
    c.advisory_ids
        .iter()
        .find(|id| id.starts_with("GHSA-"))
        .map(|id| format!("https://api.github.com/advisories/{id}"))
}

/// What an advisory reply says. A field it does not give stays empty.
pub fn parse_advisory(body: &str) -> Result<Advisory, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("not valid JSON: {e}"))?;
    let score = [
        &v["cvss"]["score"],
        &v["cvss_severities"]["cvss_v3"]["score"],
        &v["cvss_severities"]["cvss_v4"]["score"],
    ]
    .into_iter()
    .find(|n| n.as_f64().is_some_and(|x| x > 0.0))
    .map_or_else(String::new, Value::to_string);
    let text = |items: &Value, pick: fn(&Value) -> Option<&str>| {
        items
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(pick)
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    Ok(Advisory {
        score,
        cwe: text(&v["cwes"], |c| c["cwe_id"].as_str()),
        references: text(&v["references"], Value::as_str),
    })
}

/// Reads the advisory a candidate cites, keyed by the address the record names.
pub fn read_advisory(
    fetch: &dyn Fetch,
    token: Option<&str>,
    c: &Candidate,
) -> Result<BTreeMap<String, Advisory>, String> {
    let Some(api) = advisory_api(c) else {
        return Ok(BTreeMap::new());
    };
    let mut headers = vec![
        ("Accept", "application/vnd.github+json".to_string()),
        ("X-GitHub-Api-Version", "2022-11-28".to_string()),
    ];
    if let Some(token) = token {
        headers.push(("Authorization", format!("Bearer {token}")));
    }
    let body = fetch
        .get(&api, &headers)
        .and_then(|reply| expect_ok(&api, reply))?;
    Ok(BTreeMap::from([(c.url.clone(), parse_advisory(&body)?)]))
}

/// Writes one record's private half under the store.
pub fn write(store: &Path, date: Date, id: &str, text: &str) -> Result<(), String> {
    let path = store
        .join("records")
        .join(date.month_folder())
        .join(format!("{id}.toml"));
    migrate::write_atomic(&path, text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::fetch::canned::Canned;
    use std::fs;

    fn candidate(url: &str, ids: &[&str]) -> Candidate {
        let mut c = crate::collect::candidate::tests::sample(super::super::candidate::RUNTIME, 'B');
        c.url = url.into();
        c.advisory_ids = ids.iter().map(ToString::to_string).collect();
        c
    }

    #[test]
    fn the_api_address_follows_the_cited_advisory() {
        let at = |url: &str, ids: &[&str]| advisory_api(&candidate(url, ids));
        assert_eq!(
            at("https://github.com/advisories/GHSA-a", &[]).unwrap(),
            "https://api.github.com/advisories/GHSA-a"
        );
        assert_eq!(
            at("https://github.com/o/r/security/advisories/GHSA-b", &[]).unwrap(),
            "https://api.github.com/repos/o/r/security-advisories/GHSA-b"
        );
        assert_eq!(
            at("https://example.org/x", &["CVE-1", "GHSA-c"]).unwrap(),
            "https://api.github.com/advisories/GHSA-c"
        );
        assert_eq!(at("https://github.com/o/r", &[]), None);
    }

    #[test]
    fn an_advisory_gives_only_what_it_states() {
        let full = parse_advisory(
            "{\"cvss\":{\"score\":0},\"cvss_severities\":{\"cvss_v4\":{\"score\":7.5}},\"cwes\":[{\"cwe_id\":\"CWE-1\"}],\"references\":[\"https://x/commit/1\"]}",
        )
        .unwrap();
        assert_eq!((full.score.as_str(), full.cwe.len()), ("7.5", 1));
        assert_eq!(full.references, ["https://x/commit/1"]);
        assert_eq!(parse_advisory("{}").unwrap(), Advisory::default());
        assert!(parse_advisory("[").unwrap_err().contains("not valid"));
    }

    #[test]
    fn reading_sends_the_token_and_reports_a_failure() {
        let api = "https://api.github.com/advisories/GHSA-a";
        let c = candidate("https://github.com/advisories/GHSA-a", &[]);
        let fetch = Canned::new(vec![(api, 200, "{\"cvss\":{\"score\":9}}")]);
        let found = read_advisory(&fetch, Some("t"), &c).unwrap();
        assert_eq!(found[&c.url].score, "9");
        let fetch = Canned::new(vec![(api, 500, "")]);
        assert!(read_advisory(&fetch, None, &c).unwrap_err().contains("500"));
        let none = candidate("https://example.org/x", &[]);
        assert!(read_advisory(&fetch, None, &none).unwrap().is_empty());
    }

    #[test]
    fn the_private_half_is_written_under_its_month() {
        let dir = std::env::temp_dir().join(format!("mti-private-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        write(&dir, Date::parse("2026-12-29").unwrap(), "x", "a = 1\n").unwrap();
        assert_eq!(
            fs::read_to_string(dir.join("records/2026-12/x.toml")).unwrap(),
            "a = 1\n"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
