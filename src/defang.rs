//! Which links of a record are dangerous, and the defanged form the record file writes them in.
//!
//! A link is dangerous when it opens the reported artefact itself or a host the record lists as
//! an indicator. Citations of other pages stay live. The decision reads the record only, and
//! the parsed record always holds the raw address, so the machine feeds do not change.

use crate::record::Record;

/// The publisher of a source that is the repository itself, not a report about it.
const HUB_PUBLISHER: &str = "Hugging Face";

/// First path segments on the hub that are its own pages and not a repository.
const HUB_SECTIONS: [&str; 4] = ["blog", "docs", "learn", "papers"];

/// Path prefixes the hub puts before a repository's id.
const HUB_PREFIXES: [&str; 4] = ["api/models/", "api/datasets/", "datasets/", "spaces/"];

/// The address with a `hxxp` scheme and the dots of its host written as `[.]`.
pub fn defang(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_string();
    };
    let scheme = match scheme {
        "http" => "hxxp",
        "https" => "hxxps",
        other => other,
    };
    let (host, path) = split_host(rest);
    format!("{scheme}://{}{path}", host.replace('.', "[.]"))
}

/// The raw address behind a defanged one. Any other text comes back as it is.
pub fn refang(url: &str) -> String {
    let (scheme, rest) = if let Some(rest) = url.strip_prefix("hxxps://") {
        ("https", rest)
    } else if let Some(rest) = url.strip_prefix("hxxp://") {
        ("http", rest)
    } else {
        return url.to_string();
    };
    let (host, path) = split_host(rest);
    format!("{scheme}://{}{path}", host.replace("[.]", "."))
}

fn split_host(rest: &str) -> (&str, &str) {
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    rest.split_at(end)
}

/// The host and path of an address in lower case, without the scheme, `www.`, query,
/// fragment or closing slash.
fn host_and_path(url: &str) -> (String, String) {
    let lower = url.to_ascii_lowercase();
    let rest = lower.split_once("://").map_or(lower.as_str(), |(_, r)| r);
    let (host, tail) = split_host(rest);
    let path = tail.split(['?', '#']).next().unwrap_or_default();
    (
        host.strip_prefix("www.").unwrap_or(host).to_string(),
        path.trim_matches('/').to_string(),
    )
}

fn is_hub(host: &str) -> bool {
    host == "huggingface.co" || host == "hf.co"
}

fn at_or_below(path: &str, root: &str) -> bool {
    path.strip_prefix(root)
        .is_some_and(|more| more.is_empty() || more.starts_with('/'))
}

/// Whether the address is a page of one of the record's subjects.
fn opens_subject(r: &Record, url: &str) -> bool {
    let (host, path) = host_and_path(url);
    r.subjects.iter().any(|subject| {
        let repo = subject.repo.to_ascii_lowercase();
        match subject.hub.as_str() {
            "huggingface" => {
                let repo_path = HUB_PREFIXES
                    .iter()
                    .find_map(|prefix| path.strip_prefix(prefix))
                    .unwrap_or(&path);
                is_hub(&host) && at_or_below(repo_path, &repo)
            }
            "npm" => {
                (host == "npmjs.com" && at_or_below(&path, &format!("package/{repo}")))
                    || (host == "registry.npmjs.org" && at_or_below(&path, &repo))
            }
            "pypi" => {
                host == "pypi.org"
                    && (at_or_below(&path, &format!("project/{repo}"))
                        || at_or_below(&path, &format!("simple/{repo}")))
            }
            "clawhub" => host == "clawhub.ai" && path.split('/').any(|part| part == repo),
            _ => false,
        }
    })
}

/// Whether the address is a repository on the hub that the record cites as itself.
fn is_cited_repository(r: &Record, url: &str) -> bool {
    let (host, path) = host_and_path(url);
    let mut parts = path.split('/');
    let first = parts.next().unwrap_or_default();
    is_hub(&host)
        && !HUB_SECTIONS.contains(&first)
        && parts.next().is_some()
        && r.sources.iter().any(|s| {
            s.publisher == HUB_PUBLISHER && host_and_path(&s.url) == (host.clone(), path.clone())
        })
}

/// The record's indicator hosts and addresses, raw.
fn indicator_addresses(r: &Record) -> Vec<String> {
    let Some(found) = &r.indicators else {
        return Vec::new();
    };
    let net = &found.network;
    net.ip
        .iter()
        .chain(&net.domain)
        .map(|value| value.replace("[.]", ".").to_ascii_lowercase())
        .chain(net.url.iter().map(|value| {
            let (host, path) = host_and_path(&refang(value));
            if path.is_empty() {
                host
            } else {
                format!("{host}/{path}")
            }
        }))
        .collect()
}

fn is_indicator(r: &Record, url: &str) -> bool {
    let (host, path) = host_and_path(url);
    let full = format!("{host}/{path}");
    indicator_addresses(r).iter().any(|bad| {
        if bad.contains('/') {
            at_or_below(&full, bad)
        } else {
            let name = host.split(':').next().unwrap_or_default();
            name == bad || name.ends_with(&format!(".{bad}"))
        }
    })
}

/// Whether the record file must write this address defanged.
pub fn dangerous(r: &Record, url: &str) -> bool {
    opens_subject(r, url) || is_cited_repository(r, url) || is_indicator(r, url)
}

/// The address as the record file writes it.
pub fn written(r: &Record, url: &str) -> String {
    if dangerous(r, url) {
        defang(url)
    } else {
        url.to_string()
    }
}

/// Every raw text that would mean a dangerous address is in a record file.
fn needles(r: &Record) -> Vec<String> {
    let mut out = indicator_addresses(r);
    let cited = r.sources.iter().map(|s| &s.url);
    let referred = r.references.iter().map(|x| &x.url);
    for url in cited.chain(referred).filter(|url| dangerous(r, url)) {
        let (host, path) = host_and_path(url);
        out.push(format!("{host}/{path}").trim_end_matches('/').to_string());
    }
    for subject in &r.subjects {
        let repo = subject.repo.to_ascii_lowercase();
        let roots: &[&str] = match subject.hub.as_str() {
            "huggingface" => &[
                "huggingface.co/",
                "huggingface.co/datasets/",
                "huggingface.co/spaces/",
                "hf.co/",
            ],
            "npm" => &["npmjs.com/package/", "registry.npmjs.org/"],
            "pypi" => &["pypi.org/project/", "pypi.org/simple/"],
            _ => &[],
        };
        out.extend(roots.iter().map(|root| format!("{root}{repo}")));
    }
    out.sort();
    out.dedup();
    out
}

/// Whether the needle stands in the line as a whole address, not as the start of a longer name.
fn holds(line: &str, needle: &str) -> bool {
    let part_of_name = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    line.match_indices(needle).any(|(at, _)| {
        let mut after = line[at + needle.len()..].chars();
        match after.next() {
            Some('.') => !after.next().is_some_and(part_of_name),
            Some(c) => !part_of_name(c),
            None => true,
        }
    })
}

/// The lines of a record file, counted from 1, that hold a dangerous address raw.
pub fn exposed(r: &Record, text: &str) -> Vec<usize> {
    let needles = needles(r);
    text.lines()
        .enumerate()
        .filter(|(_, line)| {
            let lower = line.to_ascii_lowercase();
            needles.iter().any(|needle| holds(&lower, needle))
        })
        .map(|(index, _)| index + 1)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::indicators::{Indicators, Network};
    use crate::record::{tests::GOOD, Reference, Subject};

    fn record(hub: &str, repo: &str) -> Record {
        let mut r = crate::record::parse(GOOD).unwrap();
        r.subjects = vec![Subject {
            hub: hub.into(),
            repo: repo.into(),
            revision: String::new(),
            files: Vec::new(),
        }];
        r
    }

    #[test]
    fn defanging_hides_the_scheme_and_host_and_reads_back() {
        for (raw, safe) in [
            (
                "https://huggingface.co/Own.er/na.me",
                "hxxps://huggingface[.]co/Own.er/na.me",
            ),
            ("http://www.a.example", "hxxp://www[.]a[.]example"),
            ("https://a.example?x=1.2", "hxxps://a[.]example?x=1.2"),
            ("ftp://a.example/x", "ftp://a[.]example/x"),
        ] {
            assert_eq!(defang(raw), safe);
        }
        for raw in ["https://a.example/b.c", "http://a.example"] {
            assert_eq!(refang(&defang(raw)), raw);
        }
        assert_eq!(defang("no scheme"), "no scheme");
        assert_eq!(refang("https://a[.]example"), "https://a[.]example");
    }

    #[test]
    fn every_page_of_a_subject_is_dangerous_and_its_neighbours_are_not() {
        let r = record("huggingface", "Owner/Name");
        for url in [
            "https://huggingface.co/owner/name",
            "https://www.huggingface.co/Owner/Name/",
            "https://huggingface.co/Owner/Name/tree/main?x=1",
            "https://huggingface.co/datasets/Owner/Name",
            "http://hf.co/Owner/Name#card",
        ] {
            assert!(dangerous(&r, url), "{url}");
        }
        for url in [
            "https://huggingface.co/Owner/Name-two",
            "https://huggingface.co/Owner",
            "https://example.org/Owner/Name",
            "https://github.com/Owner/Name",
        ] {
            assert!(!dangerous(&r, url), "{url}");
            assert_eq!(written(&r, url), url);
        }
    }

    #[test]
    fn package_pages_of_a_subject_are_dangerous() {
        for (hub, url) in [
            ("npm", "https://www.npmjs.com/package/@s/p/v/1"),
            ("npm", "https://registry.npmjs.org/@s/p"),
            ("pypi", "https://pypi.org/project/@s/p/"),
            ("pypi", "https://pypi.org/simple/@s/p"),
            ("clawhub", "https://clawhub.ai/someone/skill"),
        ] {
            let repo = if hub == "clawhub" { "skill" } else { "@s/p" };
            assert!(dangerous(&record(hub, repo), url), "{url}");
        }
        for hub in ["npm", "pypi", "clawhub", "other"] {
            assert!(!dangerous(&record(hub, "p"), "https://osv.dev/p"), "{hub}");
        }
    }

    #[test]
    fn a_repository_cited_as_itself_is_dangerous_without_a_subject() {
        let mut r = record("huggingface", "a/b");
        r.subjects.clear();
        r.sources[0].publisher = HUB_PUBLISHER.into();
        for (url, expected) in [
            ("https://huggingface.co/someone/poc", true),
            ("https://huggingface.co/blog/post", false),
            ("https://huggingface.co/someone", false),
            ("https://github.com/someone/poc", false),
        ] {
            r.sources[0].url = url.into();
            assert_eq!(dangerous(&r, url), expected, "{url}");
        }
        r.sources[0].publisher = "Example Labs".into();
        assert!(!dangerous(&r, "https://huggingface.co/someone/poc"));
    }

    #[test]
    fn an_indicator_host_or_address_is_dangerous() {
        let mut r = record("huggingface", "a/b");
        assert!(!dangerous(&r, "https://evil.example/x"));
        r.indicators = Some(Indicators {
            network: Network {
                ip: vec!["203.0.113[.]7".into()],
                domain: vec!["evil[.]example".into()],
                url: vec![
                    "hxxps://shared[.]example/bad".into(),
                    "hxxp://lone[.]example".into(),
                ],
                port: Vec::new(),
            },
        });
        for url in [
            &refang("hxxp://203.0.113[.]7:8080/x"),
            "https://evil.example",
            "https://cdn.evil.example/x",
            "https://shared.example/bad/more",
            "https://lone.example/any",
        ] {
            assert!(dangerous(&r, url), "{url}");
        }
        for url in ["https://notevil.example", "https://shared.example/badge"] {
            assert!(!dangerous(&r, url), "{url}");
        }
        assert_eq!(exposed(&r, "ok\nsee evil.example.\n"), [2]);
        assert!(exposed(&r, "see evil[.]example and evil.examples").is_empty());
    }

    #[test]
    fn a_raw_dangerous_address_is_found_by_its_line() {
        let mut r = record("huggingface", "Owner/Name");
        r.references = vec![Reference {
            kind: "fix".into(),
            url: "https://huggingface.co/Owner/Name/commit/1".into(),
        }];
        for raw in [
            "https://huggingface.co/owner/name",
            "- https://huggingface.co/Owner/Name.",
            "<https://www.huggingface.co/Owner/Name/tree/main>",
            "[x](//hf.co/Owner/Name)",
            "`https://huggingface.co/datasets/Owner/Name`",
            "https://huggingface.co/spaces/Owner/Name",
        ] {
            assert_eq!(exposed(&r, raw), [1], "{raw}");
        }
        for safe in [
            "hxxps://huggingface[.]co/Owner/Name",
            "https://huggingface.co/Owner/Name-two",
            "https://huggingface.co/Owner/Name.gguf",
            "affected_who = \"Anyone who runs Owner/Name.\"",
        ] {
            assert!(exposed(&r, safe).is_empty(), "{safe}");
        }
        assert_eq!(exposed(&record("npm", "p"), "npmjs.com/package/p"), [1]);
        assert_eq!(exposed(&record("pypi", "p"), "pypi.org/project/p"), [1]);
        assert!(exposed(&record("clawhub", "p"), "clawhub.ai/x/p").is_empty());
    }
}
