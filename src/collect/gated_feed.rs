//! Vendor feeds read through the shared syndication reader and the agent gate.
//! A post that passes the gate is a lead for a person, unless it says a package
//! is malicious and names its version: then it is a malicious tool record in
//! the MT-TOOL-MALICIOUS category. Only the title and the link are kept; the text is
//! read for the gate and the package name, and never copied.

use super::candidate::{malicious_tool, one_line, tool_candidate};
use super::fetch::Fetch;
use super::source::{self, passes_agent_gate, run_source, Contract, Drift, Outcome, Unit};
use super::syndication::{self, Post};
use super::{Skips, SourceRun};
use crate::date::Date;

/// One vendor feed: its id in logs and tickets, its name, where it is read, and who wrote it.
#[derive(Debug, Clone, Copy)]
pub struct Vendor {
    pub id: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    pub publisher: &'static str,
}

pub const SNYK: Vendor = Vendor {
    id: "snyk-feed",
    name: "Snyk blog",
    url: "https://snyk.io/blog/feed/",
    publisher: "Snyk",
};

pub const UNIT42: Vendor = Vendor {
    id: "unit42-feed",
    name: "Unit 42 blog",
    url: "https://unit42.paloaltonetworks.com/feed/",
    publisher: "Unit 42",
};

pub const SOCKET: Vendor = Vendor {
    id: "socket-feed",
    name: "Socket blog",
    url: "https://socket.dev/api/blog/feed.atom",
    publisher: "Socket",
};

const CONTRACT: Contract = Contract {
    shape: "a syndication feed (RSS 2.0 or Atom) with items",
};

/// Reads one vendor feed. A feed that fails is recorded and the others still run.
pub fn collect(vendor: Vendor, fetch: &dyn Fetch, since: Date) -> SourceRun {
    run_source(&GatedFeed(vendor), fetch, since)
}

/// The vendor feed adapter.
pub struct GatedFeed(pub Vendor);

impl source::Source for GatedFeed {
    type Raw = Post;
    type Typed = Post;
    type Key = ();

    fn id(&self) -> &'static str {
        self.0.id
    }

    fn name(&self) -> &'static str {
        self.0.name
    }

    fn contract(&self) -> &Contract {
        &CONTRACT
    }

    fn units(&self) -> Vec<Unit<()>> {
        vec![Unit {
            key: (),
            label: self.0.url.to_string(),
            url: self.0.url.to_string(),
            headers: Vec::new(),
            post: None,
        }]
    }

    fn split(&self, _unit: &Unit<()>, body: &str) -> Result<Vec<Post>, Drift> {
        let posts = syndication::items(body);
        if posts.is_empty() {
            return Err(Drift {
                field: "item".into(),
                reason: "no items found in the feed".into(),
            });
        }
        Ok(posts)
    }

    fn parse(&self, raw: &Post) -> Result<Post, Drift> {
        Ok(raw.clone())
    }

    fn normalise(&self, post: &Post, since: Date) -> Result<Outcome, &'static str> {
        let published = syndication::published(post).ok_or(Skips::NO_DATE)?;
        if published < since {
            return Err(Skips::OLDER);
        }
        let text = format!("{} {}", post.title, post.text);
        if !passes_agent_gate(&text) {
            return Err(Skips::NOT_AGENT_RELATED);
        }
        // A post that says a named package and version is malicious, and names its
        // registry, is a tool record. Any other post stays a lead.
        if let Some(tool) = malicious_tool(&text) {
            return Ok(Outcome::candidate(tool_candidate(
                tool,
                &post.link,
                &post.title,
                published,
                self.0.publisher,
            )));
        }
        Ok(Outcome::Lead(format!(
            "{} post ({published}): {}, no category yet: {}",
            self.0.publisher,
            one_line(&post.title, 200),
            post.link
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::super::fetch::canned::Canned;
    use super::*;

    const SNYK_FEED: &str = include_str!("../../tests/fixtures/sources/snyk-feed.xml");

    fn since() -> Date {
        Date::parse("2000-01-01").unwrap()
    }

    fn fetch_with(body: &str) -> Canned {
        Canned::new(vec![(SNYK.url, 200, body)])
    }

    const TOOL_POST: &str = r#"<?xml version="1.0"?><rss version="2.0"><channel><title>Feed</title><item><title>Malicious npm package mcp-evil@1.0.0 steals keys</title><link>https://vendor.example/posts/mcp-evil</link><pubDate>Sat, 20 Dec 2026 10:00:00 GMT</pubDate><description>An MCP tool that exfiltrates keys.</description></item></channel></rss>"#;

    #[test]
    fn a_malicious_post_that_names_one_version_becomes_a_tool_record_for_each_vendor() {
        for vendor in [SNYK, UNIT42, SOCKET] {
            let fetch = Canned::new(vec![(vendor.url, 200, TOOL_POST)]);
            let run = collect(vendor, &fetch, since());
            assert!(run.errors.is_empty(), "{:?}", run.errors);
            assert!(run.leads.is_empty());
            assert_eq!(run.found.len(), 1, "{}", vendor.id);
            let tool = &run.found[0];
            assert_eq!(tool.kind, "malicious-skill");
            assert_eq!(tool.subjects[0].hub, "npm");
            assert_eq!(tool.subjects[0].repo, "mcp-evil");
            assert_eq!(tool.affected[0].versions, "1.0.0");
            assert_eq!(tool.sources[0].publisher, vendor.publisher);
            assert_eq!(tool.url, "https://vendor.example/posts/mcp-evil");
        }
    }

    #[test]
    fn a_malicious_post_that_names_no_registry_stays_a_lead() {
        let no_registry = TOOL_POST.replace("Malicious npm package", "Malicious package");
        let run = collect(SNYK, &fetch_with(&no_registry), since());
        assert!(run.found.is_empty());
        assert_eq!(run.leads.len(), 1);
    }

    #[test]
    fn a_post_without_one_malicious_name_and_version_stays_a_lead() {
        let flaw = TOOL_POST.replace(
            "Malicious npm package mcp-evil@1.0.0 steals keys",
            "MCP server mcp-evil@1.0.0 has a flaw",
        );
        let run = collect(SNYK, &fetch_with(&flaw), since());
        assert!(run.found.is_empty());
        assert_eq!(run.leads.len(), 1);

        let two = TOOL_POST.replace("steals keys", "and mcp-other@2.0.0 too");
        let run = collect(SNYK, &fetch_with(&two), since());
        assert!(run.found.is_empty());
        assert_eq!(run.leads.len(), 1);
    }

    #[test]
    fn the_recorded_feed_reads_and_a_post_without_an_agent_word_is_refused() {
        let run = collect(SNYK, &fetch_with(SNYK_FEED), since());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert!(run.quarantine.is_none());
        assert_eq!(run.fetched, 1);
        assert!(run.leads.is_empty());
        assert_eq!(run.skips.counts.get(Skips::NOT_AGENT_RELATED), Some(&1));
        assert_eq!(run.name, "Snyk blog");
    }

    #[test]
    fn a_post_with_an_agent_word_is_a_lead_with_its_link() {
        let mcp = SNYK_FEED.replace("Machine-Speed Attacks", "MCP Attacks");
        let run = collect(SNYK, &fetch_with(&mcp), since());
        assert_eq!(run.leads.len(), 1, "{:?}", run.leads);
        assert!(run.leads[0]
            .starts_with("Snyk post (2026-12-23): MCP Attacks Need Machine-Speed Defense"));
        assert!(run.leads[0].ends_with("https://snyk.io/blog/snyk-partners-with-cmu-cylab/"));
        assert!(run.found.is_empty());
    }

    #[test]
    fn a_post_outside_the_window_or_without_a_date_is_refused() {
        let future = Date::parse("2027-01-01").unwrap();
        let run = collect(SNYK, &fetch_with(SNYK_FEED), future);
        assert_eq!(run.skips.counts.get(Skips::OLDER), Some(&1));
        let undated = SNYK_FEED.replace("Wed, 23 Dec 2026 04:00:00 GMT", "soon");
        let run = collect(SNYK, &fetch_with(&undated), since());
        assert_eq!(run.skips.counts.get(Skips::NO_DATE), Some(&1));
    }

    #[test]
    fn an_empty_feed_quarantines_the_source() {
        let run = collect(SNYK, &fetch_with("<rss><channel></channel></rss>"), since());
        let quarantine = run.quarantine.expect("quarantined");
        assert_eq!(quarantine.source, "snyk-feed");
        assert!(run.errors[0].contains("no items found in the feed"));
    }

    #[test]
    fn a_failing_feed_is_named() {
        let http = Canned::new(vec![(SNYK.url, 503, "down")]);
        assert!(collect(SNYK, &http, since()).errors[0].contains("HTTP 503"));
        let transport = Canned::new(vec![]).with_error(Canned::failing(SNYK.url, "timed out"));
        assert!(collect(SNYK, &transport, since()).errors[0].contains("timed out"));
    }

    const UNIT42_FEED: &str = include_str!("../../tests/fixtures/sources/unit42-feed.xml");

    #[test]
    fn the_unit42_feed_reads_through_the_same_gate_under_its_own_name() {
        let fetch = Canned::new(vec![(UNIT42.url, 200, UNIT42_FEED)]);
        let run = collect(UNIT42, &fetch, since());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert_eq!(run.fetched, 1);
        assert_eq!(run.name, "Unit 42 blog");
        assert_eq!(run.leads.len() + run.skips.total(), 1);
        let at = UNIT42_FEED.find("<item>").expect("the sample has an item");
        let agent = format!(
            "{}<item><title>Agent skills</title>{}",
            &UNIT42_FEED[..at],
            &UNIT42_FEED[at + "<item>".len()..]
        );
        let run = collect(
            UNIT42,
            &Canned::new(vec![(UNIT42.url, 200, agent.as_str())]),
            since(),
        );
        assert_eq!(run.leads.len(), 1, "{:?}", run.leads);
        assert!(run.leads[0].starts_with("Unit 42 post (2026-12-23):"));
        let empty = Canned::new(vec![(UNIT42.url, 200, "<rss><channel></channel></rss>")]);
        assert!(collect(UNIT42, &empty, since()).quarantine.is_some());
    }

    const SOCKET_FEED: &str = include_str!("../../tests/fixtures/sources/socket-feed.xml");

    #[test]
    fn the_socket_atom_feed_reads_through_the_same_gate_under_its_own_name() {
        let fetch = Canned::new(vec![(SOCKET.url, 200, SOCKET_FEED)]);
        let run = collect(SOCKET, &fetch, since());
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert_eq!(run.fetched, 1);
        assert_eq!(run.name, "Socket blog");
        assert_eq!(run.skips.counts.get(Skips::NOT_AGENT_RELATED), Some(&1));
        let mcp = SOCKET_FEED.replace("pyxcp Supply Chain Compromise", "MCP Server Compromise");
        let lead = collect(
            SOCKET,
            &Canned::new(vec![(SOCKET.url, 200, mcp.as_str())]),
            since(),
        );
        assert_eq!(lead.leads.len(), 1, "{:?}", lead.leads);
        assert!(lead.leads[0].starts_with("Socket post ("));
        let empty = Canned::new(vec![(SOCKET.url, 200, "<feed></feed>")]);
        assert!(collect(SOCKET, &empty, since()).quarantine.is_some());
    }
}
