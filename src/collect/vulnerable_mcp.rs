//! The Vulnerable MCP Project page, read as a whole. Each card on the page
//! carries its title, date, category, severity, impact and CVE ids as data
//! attributes, and a link to its own page. The page is checked before any card
//! is used: a page with fewer cards than expected is a changed page, and a card
//! without its attributes is an item that drifted. Most cards are vulnerabilities,
//! so a card is a lead for a person. A card becomes a malicious tool record only
//! when its title says a named package and version is malicious.

use super::candidate::{malicious_tool, one_line, tool_candidate};
use super::fetch::Fetch;
use super::source::{self, passes_agent_gate, run_source, Contract, Drift, Outcome, Unit};
use super::syndication::attribute;
use super::{Skips, SourceRun};
use crate::date::Date;

pub const URL: &str = "https://vulnerablemcp.info/";

/// The fewest cards a page may show. The recorded page showed 50, so 40 is a
/// fifth below it: a page under that is a changed page, not a quiet week.
pub const MIN_CARDS: usize = 40;

/// Marks the start of each card.
const CARD_CLASS: &str = "class=\"vulnerability-card\"";

/// The data attributes every card must carry.
const REQUIRED: [&str; 6] = [
    "data-title",
    "data-date",
    "data-category",
    "data-severity",
    "data-impact",
    "data-cveids",
];

const CONTRACT: Contract = Contract {
    shape: "a page with at least 40 vulnerability cards, each with data-title, data-date, data-category, data-severity, data-impact and data-cveids",
};

/// Reads the page. A page that fails is recorded and the other sources still run.
pub fn collect(fetch: &dyn Fetch, since: Date) -> SourceRun {
    run_source(&VulnerableMcp, fetch, since)
}

/// One card, read from its data attributes and its title link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub title: String,
    pub date: Date,
    pub link: String,
}

/// The Vulnerable MCP Project page adapter.
pub struct VulnerableMcp;

impl source::Source for VulnerableMcp {
    type Raw = String;
    type Typed = Card;
    type Key = ();

    fn id(&self) -> &'static str {
        "vulnerable-mcp"
    }

    fn name(&self) -> &'static str {
        "Vulnerable MCP Project"
    }

    fn contract(&self) -> &Contract {
        &CONTRACT
    }

    fn units(&self) -> Vec<Unit<()>> {
        vec![Unit {
            key: (),
            label: URL.to_string(),
            url: URL.to_string(),
            headers: Vec::new(),
            post: None,
        }]
    }

    fn split(&self, _unit: &Unit<()>, body: &str) -> Result<Vec<String>, Drift> {
        let starts: Vec<usize> = body.match_indices(CARD_CLASS).map(|(at, _)| at).collect();
        let cards: Vec<String> = starts
            .iter()
            .enumerate()
            .map(|(i, &start)| {
                let end = starts.get(i + 1).copied().unwrap_or(body.len());
                body[start..end].to_string()
            })
            .collect();
        if cards.len() < MIN_CARDS {
            return Err(Drift {
                field: "vulnerability-card".into(),
                reason: format!(
                    "the page shows {} vulnerability cards, fewer than the {MIN_CARDS} it is expected to list",
                    cards.len()
                ),
            });
        }
        Ok(cards)
    }

    fn parse(&self, block: &String) -> Result<Card, Drift> {
        let tag = block.split('>').next().unwrap_or(block.as_str());
        for name in REQUIRED {
            required(tag, name)?;
        }
        let title = required(tag, "data-title")?;
        let date_text = required(tag, "data-date")?;
        let date = Date::parse(&date_text).map_err(|error| Drift {
            field: "data-date".into(),
            reason: format!("a card date is not a calendar date: {error}"),
        })?;
        let link = link_of(block)?;
        Ok(Card { title, date, link })
    }

    fn normalise(&self, card: &Card, since: Date) -> Result<Outcome, &'static str> {
        if card.date < since {
            return Err(Skips::OLDER);
        }
        if !passes_agent_gate(&card.title) {
            return Err(Skips::NOT_AGENT_RELATED);
        }
        if let Some(tool) = malicious_tool(&card.title) {
            return Ok(Outcome::candidate(tool_candidate(
                tool,
                &card.link,
                &card.title,
                card.date,
                "Vulnerable MCP Project",
            )));
        }
        Ok(Outcome::Lead(format!(
            "Vulnerable MCP Project entry ({}): {}, no category yet: {}",
            card.date,
            one_line(&card.title, 200),
            card.link
        )))
    }
}

/// The value of a data attribute on a card's opening tag, or the drift that names it.
fn required(tag: &str, name: &str) -> Result<String, Drift> {
    attribute(tag, name).ok_or_else(|| Drift {
        field: name.into(),
        reason: format!("a card has no {name} attribute"),
    })
}

/// The card's own page, from its title link. The link is the anchor that holds
/// the `issue-title-link` class, and it must point into the vulnerability pages.
fn link_of(block: &str) -> Result<String, Drift> {
    let at = block.find("issue-title-link").ok_or_else(|| Drift {
        field: "issue-title-link".into(),
        reason: "a card has no title link".into(),
    })?;
    let open = block[..at].rfind("<a").ok_or_else(|| Drift {
        field: "issue-title-link".into(),
        reason: "a card's title link has no opening anchor".into(),
    })?;
    let href = attribute(&block[open..at], "href").ok_or_else(|| Drift {
        field: "href".into(),
        reason: "a card's title link has no href".into(),
    })?;
    if !href.starts_with("vuln/") {
        return Err(Drift {
            field: "href".into(),
            reason: "a card links outside the vulnerability pages".into(),
        });
    }
    Ok(format!("{URL}{href}"))
}

#[cfg(test)]
mod tests {
    use super::super::fetch::canned::Canned;
    use super::*;

    const RECORDED: &str = include_str!("../../tests/fixtures/sources/vulnerable-mcp.html");

    fn since() -> Date {
        Date::parse("2000-01-01").unwrap()
    }

    /// One card in the shape the recorded page uses.
    fn card(title: &str, date: &str, href: &str) -> String {
        format!(
            "<div class=\"vulnerability-card\"\n data-category=\"tool-poisoning\" data-severity=\"high\" data-impact=\"7\" data-date=\"{date}\" data-title=\"{title}\" data-cveids=\"\">\n<div class=\"card-header\">\n<a href=\"{href}\" class=\"issue-title-link\">\n</div>\n"
        )
    }

    /// A page of `n` agent cards.
    fn page(n: usize) -> String {
        (0..n)
            .map(|i| {
                card(
                    &format!("MCP server flaw {i}"),
                    "2026-02-04",
                    "vuln/flaw.html",
                )
            })
            .collect::<Vec<_>>()
            .concat()
    }

    /// A page of 40 cards with one card swapped for `odd`.
    fn page_with(odd: &str) -> String {
        format!("{}{odd}", page(39))
    }

    fn run_on(body: &str) -> SourceRun {
        collect(&Canned::new(vec![(URL, 200, body)]), since())
    }

    fn refused(run: &SourceRun) -> usize {
        run.skips
            .counts
            .get(Skips::NOT_AGENT_RELATED)
            .copied()
            .unwrap_or(0)
    }

    #[test]
    fn the_recorded_page_reads_every_card_as_a_lead_or_a_refusal() {
        let run = run_on(RECORDED);
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert!(run.quarantine.is_none());
        assert_eq!(run.fetched, 50);
        assert_eq!(run.leads.len() + refused(&run), 50);
        assert!(run.leads.iter().any(|lead| lead
            .starts_with("Vulnerable MCP Project entry (2026-")
            && lead.contains("https://vulnerablemcp.info/vuln/")));
        assert_eq!(run.name, "Vulnerable MCP Project");
    }

    #[test]
    fn a_page_under_the_card_floor_quarantines_the_source() {
        let run = run_on(&page(25));
        let quarantine = run.quarantine.expect("a half page must quarantine");
        assert_eq!(quarantine.source, "vulnerable-mcp");
        assert_eq!(quarantine.field, "vulnerability-card");
        assert!(run.leads.is_empty());
    }

    #[test]
    fn exactly_the_card_floor_is_read_and_one_under_is_not() {
        assert!(run_on(&page(MIN_CARDS)).quarantine.is_none());
        assert!(run_on(&page(MIN_CARDS - 1)).quarantine.is_some());
    }

    #[test]
    fn a_page_with_no_cards_quarantines_the_source() {
        let run = run_on("<html><body>Maintenance</body></html>");
        assert!(run.quarantine.is_some());
    }

    #[test]
    fn a_card_missing_an_attribute_is_one_item_drift_and_names_it() {
        let bare = "<div class=\"vulnerability-card\"\n data-severity=\"high\" data-date=\"2026-02-04\" data-title=\"MCP x\" data-cveids=\"\">\n<a href=\"vuln/x.html\" class=\"issue-title-link\">\n";
        let run = run_on(&page_with(bare));
        assert!(run.quarantine.is_none());
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
        assert!(run.errors[0].contains("data-category"), "{:?}", run.errors);
    }

    #[test]
    fn a_card_with_a_bad_date_is_one_item_drift() {
        let run = run_on(&page_with(&card("MCP x", "2026-13-40", "vuln/x.html")));
        assert!(run.quarantine.is_none());
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
        assert!(run.errors[0].contains("calendar date"), "{:?}", run.errors);
    }

    #[test]
    fn a_card_without_a_title_link_is_one_item_drift() {
        let bare = "<div class=\"vulnerability-card\"\n data-category=\"c\" data-severity=\"high\" data-impact=\"7\" data-date=\"2026-02-04\" data-title=\"MCP x\" data-cveids=\"\">\n<div class=\"card-header\">\n";
        let run = run_on(&page_with(bare));
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
        assert!(
            run.errors[0].contains("has no title link"),
            "{:?}",
            run.errors
        );
    }

    #[test]
    fn a_title_link_with_no_opening_anchor_is_one_item_drift() {
        let bare = "<div class=\"vulnerability-card\"\n data-category=\"c\" data-severity=\"high\" data-impact=\"7\" data-date=\"2026-02-04\" data-title=\"MCP x\" data-cveids=\"\">\n<div class=\"issue-title-link\">\n";
        let run = run_on(&page_with(bare));
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
        assert!(run.errors[0].contains("opening anchor"), "{:?}", run.errors);
    }

    #[test]
    fn a_title_link_with_no_href_is_one_item_drift() {
        let bare = "<div class=\"vulnerability-card\"\n data-category=\"c\" data-severity=\"high\" data-impact=\"7\" data-date=\"2026-02-04\" data-title=\"MCP x\" data-cveids=\"\">\n<a class=\"issue-title-link\">\n";
        let run = run_on(&page_with(bare));
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
        assert!(run.errors[0].contains("no href"), "{:?}", run.errors);
    }

    #[test]
    fn a_link_outside_the_vulnerability_pages_is_one_item_drift() {
        let run = run_on(&page_with(&card(
            "MCP x",
            "2026-02-04",
            "https://elsewhere.example/x",
        )));
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
        assert!(
            run.errors[0].contains("outside the vulnerability pages"),
            "{:?}",
            run.errors
        );
    }

    #[test]
    fn a_card_dated_before_the_window_is_skipped_as_older() {
        let body = page(MIN_CARDS);
        let run = collect(
            &Canned::new(vec![(URL, 200, body.as_str())]),
            Date::parse("2027-01-01").unwrap(),
        );
        assert!(run.leads.is_empty());
        assert_eq!(
            run.skips.counts.get(Skips::OLDER).copied().unwrap_or(0),
            MIN_CARDS
        );
    }

    #[test]
    fn a_malicious_card_that_names_no_registry_stays_a_lead() {
        let run = run_on(&page_with(&card(
            "Malicious mcp-proxy@1.4.2 package steals keys",
            "2026-02-04",
            "vuln/proxy.html",
        )));
        assert!(run.found.is_empty());
        assert_eq!(run.leads.len(), 40);
    }

    #[test]
    fn a_card_that_says_a_named_version_is_malicious_becomes_a_tool_record() {
        let run = run_on(&page_with(&card(
            "Malicious npm package mcp-proxy@1.4.2 steals keys",
            "2026-02-04",
            "vuln/proxy.html",
        )));
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert_eq!(run.found.len(), 1);
        assert_eq!(run.found[0].subjects[0].repo, "mcp-proxy");
        assert_eq!(run.found[0].affected[0].versions, "1.4.2");
        assert_eq!(run.found[0].sources[0].publisher, "Vulnerable MCP Project");
        assert_eq!(run.leads.len(), 39);
    }

    #[test]
    fn the_recorded_page_names_no_malicious_tool_so_it_gives_no_record() {
        let run = run_on(RECORDED);
        assert!(run.found.is_empty());
    }

    #[test]
    fn a_flaw_that_names_a_version_stays_a_lead() {
        let run = run_on(&page_with(&card(
            "MCP proxy@1.4.2 flaw",
            "2026-02-04",
            "vuln/proxy.html",
        )));
        assert!(run.found.is_empty());
        assert_eq!(run.leads.len(), 40);
    }

    #[test]
    fn a_card_without_an_agent_word_is_refused_by_the_shared_gate() {
        let run = run_on(&page_with(&card(
            "Cloud dashboard flaw",
            "2026-02-04",
            "vuln/x.html",
        )));
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert_eq!(refused(&run), 1);
        assert_eq!(run.leads.len(), 39);
    }
}
