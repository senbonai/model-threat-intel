//! JFrog's blog feed, read for posts about malicious models. A post becomes a
//! candidate only when it names a Hugging Face model repository and a category
//! that JFrog itself publishes for the behaviour. The post is a vendor write up
//! (grade B), and the source does not state a proof of concept, so the record
//! is held for an operator.

use super::candidate::{grade, one_line, Candidate, MALICIOUS};
use super::fetch::Fetch;
use super::source::{self, run_source, Contract, Drift, Outcome, Unit};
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub title: String,
    pub link: String,
    pub pub_date: String,
    pub text: String,
}

/// Reads the feed, filters it, and turns posts into candidates.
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
    type Raw = Item;
    type Typed = Item;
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

    fn split(&self, _unit: &Unit<()>, body: &str) -> Result<Vec<Item>, Drift> {
        let found = items(body);
        if found.is_empty() {
            return Err(Drift {
                field: "item".into(),
                reason: "no items found in the feed".into(),
            });
        }
        Ok(found)
    }

    fn parse(&self, raw: &Item) -> Result<Item, Drift> {
        Ok(raw.clone())
    }

    fn normalise(&self, item: &Item, since: Date) -> Result<Outcome, &'static str> {
        candidate(item, since, self.taxonomy).map(Outcome::candidate)
    }
}

fn candidate(item: &Item, since: Date, taxonomy: &Taxonomy) -> Result<Candidate, &'static str> {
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

/// Reads every `<item>` of an RSS 2.0 document.
pub fn items(xml: &str) -> Vec<Item> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<item>").or_else(|| rest.find("<item ")) {
        let after = &rest[start..];
        let end = match after.find("</item>") {
            Some(end) => end,
            None => break,
        };
        let block = &after[..end];
        let text = [
            element(block, "description"),
            element(block, "content:encoded"),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
        out.push(Item {
            title: element(block, "title").unwrap_or_default(),
            link: element(block, "link").unwrap_or_default(),
            pub_date: element(block, "pubDate").unwrap_or_default(),
            text,
        });
        rest = &after[end + "</item>".len()..];
    }
    out
}

/// The decoded text of the first `<name>` element in `block`, or `None`.
fn element(block: &str, name: &str) -> Option<String> {
    let open = format!("<{name}>");
    let start = block.find(&open)? + open.len();
    let close = format!("</{name}>");
    let end = block[start..].find(&close)? + start;
    Some(decode(&block[start..end]))
}

/// Strips a CDATA wrapper and decodes the common XML entities.
fn decode(raw: &str) -> String {
    let inner = raw
        .trim()
        .strip_prefix("<![CDATA[")
        .and_then(|s| s.strip_suffix("]]>"))
        .unwrap_or(raw.trim());
    inner
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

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

    fn item(title: &str, text: &str) -> Item {
        Item {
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

    #[test]
    fn rss_items_are_read_with_cdata_and_entities() {
        let xml = "<rss><channel><item><title>Fish &amp; chips &#039;x&#039;</title><link>https://e.x/1</link><pubDate>Thu, 17 Dec 2026 15:28:07 +0000</pubDate><description><![CDATA[<p>model &lt;b&gt;</p>]]></description><content:encoded>more</content:encoded></item><item><title>Second</title></item></channel></rss>";
        let found = items(xml);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].title, "Fish & chips 'x'");
        assert_eq!(found[0].link, "https://e.x/1");
        assert!(found[0].text.contains("<p>model <b></p>"));
        assert!(found[0].text.contains("more"));
        assert_eq!(found[1].link, "");
        assert_eq!(found[1].text, "");
    }

    #[test]
    fn an_unclosed_item_is_ignored_and_a_space_form_is_read() {
        assert!(items("<item><title>x</title>").is_empty());
        let spaced = items("<item xmlns=\"\"><title>y</title></item>");
        assert_eq!(spaced.len(), 1);
        assert_eq!(spaced[0].title, "y");
    }
}
