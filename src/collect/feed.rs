//! JFrog's blog feed, read for posts about malicious models. A post becomes a
//! candidate only when it names a Hugging Face model repository and a category
//! that JFrog itself publishes for the behaviour. The post is a vendor write up
//! (grade B), and the source does not state a proof of concept, so the record
//! is held for an operator.

use super::candidate::{grade, malicious_tool, one_line, tool_candidate, Candidate, MALICIOUS};
use super::fetch::Fetch;
use super::source::{self, run_source, Contract, Drift, Outcome, Unit};
use super::syndication::{self, Post};
use super::{Skips, SourceRun};
use crate::date::Date;
use crate::record::{Source, Subject};
use crate::taxonomy::Taxonomy;

pub const FEED_URL: &str = "https://jfrog.com/blog/feed/";

const KEYWORDS: [&str; 6] = [
    "malicious",
    "backdoor",
    "pickle",
    "malware",
    "deserializ",
    "payload",
];
const NOT_MODEL_OWNERS: [&str; 7] = [
    "datasets",
    "spaces",
    "docs",
    "blog",
    "papers",
    "models",
    "collections",
];

/// One item of the feed, with its text fields decoded.
pub fn collect(fetch: &dyn Fetch, since: Date, taxonomy: &Taxonomy) -> SourceRun {
    run_source(&JfrogFeed { taxonomy }, fetch, since)
}

/// The JFrog blog adapter: one feed, read through the taxonomy for its categories.
pub struct JfrogFeed<'a> {
    pub taxonomy: &'a Taxonomy,
}

const CONTRACT: Contract = Contract {
    shape: "an RSS 2.0 feed with items",
};

impl source::Source for JfrogFeed<'_> {
    type Raw = Post;
    type Typed = Post;
    type Key = ();

    fn id(&self) -> &'static str {
        "jfrog-feed"
    }

    fn name(&self) -> &'static str {
        "JFrog blog feed"
    }

    fn contract(&self) -> &Contract {
        &CONTRACT
    }

    fn units(&self) -> Vec<Unit<()>> {
        vec![Unit {
            key: (),
            label: FEED_URL.to_string(),
            url: FEED_URL.to_string(),
            headers: Vec::new(),
            post: None,
        }]
    }

    fn split(&self, _unit: &Unit<()>, body: &str) -> Result<Vec<Post>, Drift> {
        let found = syndication::items(body);
        if found.is_empty() {
            return Err(Drift {
                field: "item".into(),
                reason: "no items found in the feed".into(),
            });
        }
        Ok(found)
    }

    fn parse(&self, raw: &Post) -> Result<Post, Drift> {
        Ok(raw.clone())
    }

    fn normalise(&self, item: &Post, since: Date) -> Result<Outcome, &'static str> {
        if is_skill_post(item) {
            return skill_outcome(item, since);
        }
        candidate(item, since, self.taxonomy).map(Outcome::candidate)
    }
}

/// A malicious post about agent skills that names no model. A skill has no
/// repository this adapter can check, so the post is a lead for a person.
fn is_skill_post(item: &Post) -> bool {
    let lower = format!("{} {}", item.title, item.text).to_ascii_lowercase();
    lower.contains("skill")
        && !lower.contains("model")
        && KEYWORDS.iter().any(|k| lower.contains(k))
}

/// A skill post is a malicious tool record when it says a named package and
/// version is malicious and names its registry. Any other skill post is a lead.
fn skill_outcome(item: &Post, since: Date) -> Result<Outcome, &'static str> {
    let published = Date::parse_rfc2822(&item.pub_date).ok_or(Skips::NO_DATE)?;
    if published < since {
        return Err(Skips::OLDER);
    }
    if let Some(tool) = malicious_tool(&format!("{} {}", item.title, item.text)) {
        return Ok(Outcome::candidate(tool_candidate(
            tool,
            &item.link,
            &item.title,
            published,
            "JFrog",
        )));
    }
    Ok(Outcome::Lead(format!(
        "JFrog skill post ({published}): {}, no category yet: {}",
        one_line(&item.title, 200),
        item.link
    )))
}

fn candidate(item: &Post, since: Date, taxonomy: &Taxonomy) -> Result<Candidate, &'static str> {
    let lower = format!("{} {}", item.title, item.text).to_ascii_lowercase();
    let about_malicious_models =
        lower.contains("model") && KEYWORDS.iter().any(|k| lower.contains(k));
    if !about_malicious_models {
        return Err(Skips::NOT_A_MODEL_THREAT);
    }
    let published = Date::parse_rfc2822(&item.pub_date).ok_or(Skips::NO_DATE)?;
    if published < since {
        return Err(Skips::OLDER);
    }
    let repo = huggingface_repo(&item.text).ok_or(Skips::NO_MODEL_REPO)?;
    let categories = jfrog_categories(taxonomy, &item.text);
    if categories.is_empty() {
        return Err(Skips::NO_CATEGORY);
    }
    let first = taxonomy.get(&categories[0]).ok_or(Skips::NO_CATEGORY)?;
    let title = one_line(&item.title, 200);
    Ok(Candidate {
        kind: MALICIOUS,
        url: item.link.clone(),
        title: title.clone(),
        date: published,
        categories,
        layer: first.layer.clone(),
        severity: first.severity.clone(),
        confidence: grade(true, false),
        poc: false,
        disputed: false,
        subjects: vec![Subject {
            hub: "huggingface".into(),
            repo,
            revision: String::new(),
            files: vec![],
        }],
        affected: vec![],
        sources: vec![Source {
            url: item.link.clone(),
            publisher: "JFrog".into(),
            published,
            primary: true,
            analyst: None,
        }],
        summary: title,
        advisory_ids: vec![],
        defaulted: vec!["poc".into(), "severity".into(), "real_harm".into()],
    })
}

/// The first Hugging Face model repository the text links to, as owner/name.
pub fn huggingface_repo(text: &str) -> Option<String> {
    let mut rest = text;
    while let Some(at) = rest.find("huggingface.co/") {
        let after = &rest[at + "huggingface.co/".len()..];
        let token: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
            .collect();
        let mut parts = token.split('/');
        let owner = parts.next().unwrap_or("");
        let name = parts.next().unwrap_or("").trim_end_matches('.');
        if !owner.is_empty() && !name.is_empty() && !NOT_MODEL_OWNERS.contains(&owner) {
            return Some(format!("{owner}/{name}"));
        }
        rest = after;
    }
    None
}

/// The categories whose names JFrog publishes and that appear in the text.
fn jfrog_categories(taxonomy: &Taxonomy, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for category in taxonomy.all() {
        if !category.kinds.iter().any(|k| k == MALICIOUS) {
            continue;
        }
        let names = category
            .vendors
            .get("jfrog")
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        if names.iter().any(|name| text.contains(name.as_str())) {
            found.push(category.id.clone());
        }
    }
    found
}
#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::super::fetch::canned::Canned;
    use super::*;

    const FEED: &str = include_str!("../../tests/fixtures/collect/jfrog-feed.xml");

    fn taxonomy() -> Taxonomy {
        Taxonomy::load(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/taxonomy/categories.toml"
        )))
        .unwrap()
    }

    fn since() -> Date {
        Date::parse("2000-01-01").unwrap()
    }

    fn item(title: &str, text: &str) -> Post {
        Post {
            title: title.into(),
            link: "https://jfrog.com/blog/example/".into(),
            pub_date: "Wed, 16 Dec 2026 22:29:59 +0000".into(),
            text: text.into(),
        }
    }

    #[test]
    fn the_recorded_feed_reads_and_nothing_is_a_model_threat() {
        let fetch = Canned::new(vec![(FEED_URL, 200, FEED)]);
        let run = collect(&fetch, since(), &taxonomy());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert_eq!(run.fetched, 4);
        assert!(run.found.is_empty());
        assert_eq!(run.skips.total(), 4);
    }

    #[test]
    fn a_feed_fetch_failure_is_a_named_error() {
        let fetch = Canned::new(vec![(FEED_URL, 503, "down")]);
        let run = collect(&fetch, since(), &taxonomy());
        assert!(run.errors[0].contains("HTTP 503"));
        let transport = Canned::new(vec![]).with_error(Canned::failing(FEED_URL, "timed out"));
        assert!(collect(&transport, since(), &taxonomy()).errors[0].contains("timed out"));
    }

    #[test]
    fn a_feed_with_no_items_is_an_error() {
        let fetch = Canned::new(vec![(FEED_URL, 200, "<rss></rss>")]);
        let run = collect(&fetch, since(), &taxonomy());
        assert!(run.errors[0].contains("no items"));
        assert!(
            run.quarantine.is_some(),
            "an empty feed is a contract break"
        );
    }

    #[test]
    fn a_skill_post_with_a_malicious_keyword_is_a_lead_with_no_category() {
        let t = taxonomy();
        let post = item(
            "Malicious skill steals keys",
            "A skill that exfiltrates tokens.",
        );
        match source::Source::normalise(&JfrogFeed { taxonomy: &t }, &post, since()) {
            Ok(Outcome::Lead(text)) => {
                assert!(text.starts_with(
                    "JFrog skill post (2026-12-16): Malicious skill steals keys, no category yet:"
                ));
            }
            other => panic!("expected a lead, got {other:?}"),
        }
    }

    #[test]
    fn a_skill_post_that_names_a_registry_and_one_version_is_a_tool_record() {
        let t = taxonomy();
        let post = item(
            "Malicious npm skill mcp-evil@1.0.0 steals keys",
            "A skill that exfiltrates tokens.",
        );
        match source::Source::normalise(&JfrogFeed { taxonomy: &t }, &post, since()) {
            Ok(Outcome::Candidate(c)) => {
                assert_eq!(c.kind, "malicious-skill");
                assert_eq!(c.subjects[0].hub, "npm");
                assert_eq!(c.subjects[0].repo, "mcp-evil");
                assert_eq!(c.affected[0].versions, "1.0.0");
                assert_eq!(c.sources[0].publisher, "JFrog");
                assert_eq!(c.url, "https://jfrog.com/blog/example/");
            }
            other => panic!("expected a candidate, got {other:?}"),
        }
    }

    #[test]
    fn a_skill_post_that_names_no_registry_stays_a_lead() {
        let t = taxonomy();
        let post = item(
            "Malicious skill mcp-evil@1.0.0 steals keys",
            "A skill that exfiltrates tokens.",
        );
        let outcome = source::Source::normalise(&JfrogFeed { taxonomy: &t }, &post, since());
        assert!(matches!(outcome, Ok(Outcome::Lead(_))), "{outcome:?}");
    }

    #[test]
    fn a_skill_post_is_refused_without_a_keyword_or_when_it_is_old_or_undated() {
        let t = taxonomy();
        let feed = JfrogFeed { taxonomy: &t };
        let plain = item("New skill release", "Adds a formatter.");
        assert_eq!(
            source::Source::normalise(&feed, &plain, since()).unwrap_err(),
            Skips::NOT_A_MODEL_THREAT
        );
        let malicious = item("Malicious skill", "A payload.");
        let future = Date::parse("2027-01-01").unwrap();
        assert_eq!(
            source::Source::normalise(&feed, &malicious, future).unwrap_err(),
            Skips::OLDER
        );
        let mut undated = malicious.clone();
        undated.pub_date = "soon".into();
        assert_eq!(
            source::Source::normalise(&feed, &undated, since()).unwrap_err(),
            Skips::NO_DATE
        );
    }

    #[test]
    fn a_post_that_names_a_model_stays_on_the_model_path() {
        let t = taxonomy();
        let both = item(
            "Malicious skill and model",
            "A skill that ships a pickle payload.",
        );
        assert_eq!(
            source::Source::normalise(&JfrogFeed { taxonomy: &t }, &both, since()).unwrap_err(),
            Skips::NO_MODEL_REPO
        );
    }

    #[test]
    fn a_model_post_with_a_repo_and_a_jfrog_name_becomes_a_held_candidate() {
        let post = item(
            "Malicious model with a pickle payload",
            "Found on huggingface.co/evil-org/bad-model, uses PICKLE-MALCODE to run code.",
        );
        let c = candidate(&post, since(), &taxonomy()).unwrap();
        assert_eq!(c.kind, MALICIOUS);
        assert_eq!(c.confidence, 'B');
        assert!(c.sources[0].primary);
        assert_eq!(c.subjects[0].repo, "evil-org/bad-model");
        assert!(c.categories.contains(&"MT-EXEC-DESERIALISE".to_string()));
        assert!(c.defaulted.contains(&"poc".to_string()));
        assert_eq!(c.date.to_string(), "2026-12-16");
    }

    #[test]
    fn each_refusal_for_a_model_post_has_its_reason() {
        let t = taxonomy();
        let off_topic = item("Cloud costs", "Nothing here about models.");
        assert_eq!(
            candidate(&off_topic, since(), &t).unwrap_err(),
            Skips::NOT_A_MODEL_THREAT
        );
        let mut no_date = item("Malicious model", "huggingface.co/a/b PICKLE-MALCODE");
        no_date.pub_date = "soon".into();
        assert_eq!(
            candidate(&no_date, since(), &t).unwrap_err(),
            Skips::NO_DATE
        );
        let mut old = item("Malicious model", "huggingface.co/a/b PICKLE-MALCODE");
        old.pub_date = "Wed, 16 Dec 2026 22:29:59 +0000".into();
        assert_eq!(
            candidate(&old, Date::parse("2027-01-01").unwrap(), &t).unwrap_err(),
            Skips::OLDER
        );
        let no_repo = item(
            "Malicious model",
            "A pickle payload, PICKLE-MALCODE, no link.",
        );
        assert_eq!(
            candidate(&no_repo, since(), &t).unwrap_err(),
            Skips::NO_MODEL_REPO
        );
        let no_cat = item("Malicious model", "huggingface.co/a/b a pickle payload");
        assert_eq!(
            candidate(&no_cat, since(), &t).unwrap_err(),
            Skips::NO_CATEGORY
        );
    }

    #[test]
    fn huggingface_repos_skip_site_sections() {
        assert_eq!(
            huggingface_repo("see huggingface.co/datasets/x/y then huggingface.co/owner/name."),
            Some("owner/name".into())
        );
        assert_eq!(huggingface_repo("huggingface.co/blog/post"), None);
        assert_eq!(huggingface_repo("huggingface.co/onlyowner"), None);
        assert_eq!(huggingface_repo("huggingface.co/"), None);
        assert_eq!(huggingface_repo("no link"), None);
        assert_eq!(
            huggingface_repo("huggingface.co/a.b/c_d-e"),
            Some("a.b/c_d-e".into())
        );
    }
}
