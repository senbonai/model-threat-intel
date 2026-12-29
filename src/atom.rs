//! The Atom feed, written to `dist/feed.atom` by `mti build`.
//!
//! It lists the newest [`ENTRIES`] records by the day they were added to the archive, with
//! their id, title, category, dates and link only. Every timestamp comes from a record, so
//! the same records always give the same bytes.

use std::collections::BTreeMap;

use crate::date::Date;
use crate::record::Record;

/// The number of records the feed holds.
pub const ENTRIES: usize = 100;

const REPOSITORY: &str = "https://github.com/senbonai/model-threat-intel";
const SELF: &str =
    "https://raw.githubusercontent.com/senbonai/model-threat-intel/dev/dist/feed.atom";
/// The feed's time when the archive holds no record.
const EMPTY: &str = "1970-01-01";

/// The public address of a record's file.
pub fn record_url(record: &Record) -> String {
    format!(
        "{REPOSITORY}/blob/dev/records/{}/{}.md",
        record.date.month_folder(),
        record.id
    )
}

struct Entry {
    /// The address the entry was first published under, which stays its id.
    first_link: String,
    line: String,
    title: String,
    terms: Vec<String>,
    link: String,
    changed: Date,
}

/// The newest records seen so far, never more than [`ENTRIES`] of them.
#[derive(Default)]
pub struct Feed {
    newest: BTreeMap<(Date, Date, String), Entry>,
}

impl Feed {
    pub fn push(&mut self, record: &Record) {
        let added = record.added_on();
        let mut terms = record.categories.clone();
        if record.disputed {
            terms.push("disputed".to_string());
        }
        if record.withdrawn {
            terms.push("withdrawn".to_string());
        }
        let mut first = record.clone();
        if let Some(old) = record.aliases.first() {
            first.id = old.clone();
        }
        let entry = Entry {
            first_link: record_url(&first),
            line: record.public_line.clone(),
            title: record.title.clone(),
            terms,
            link: record_url(record),
            changed: record.withdrawn_on.map_or(added, |on| on.max(added)),
        };
        self.newest
            .insert((added, record.date, record.id.clone()), entry);
        if self.newest.len() > ENTRIES {
            self.newest.pop_first();
        }
    }

    pub fn finish(&self) -> String {
        let updated = self
            .newest
            .values()
            .map(|entry| entry.changed)
            .max()
            .map_or_else(|| EMPTY.to_string(), |day| day.to_string());
        let mut out = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
             <feed xmlns=\"http://www.w3.org/2005/Atom\">\n\
             \x20 <id>{SELF}</id>\n\
             \x20 <title>Model threat intelligence</title>\n\
             \x20 <updated>{updated}T00:00:00Z</updated>\n\
             \x20 <author><name>Senbonzakura</name></author>\n\
             \x20 <rights>CC BY 4.0</rights>\n\
             \x20 <link rel=\"self\" type=\"application/atom+xml\" href=\"{SELF}\"/>\n\
             \x20 <link rel=\"alternate\" href=\"{REPOSITORY}\"/>\n"
        );
        for ((added, date, id), entry) in self.newest.iter().rev() {
            let link = escape(&entry.link);
            out.push_str(&format!(
                "  <entry>\n    <id>{}</id>\n    <title>{}</title>\n    <published>{added}T00:00:00Z</published>\n    <updated>{}T00:00:00Z</updated>\n    <link rel=\"alternate\" href=\"{link}\"/>\n",
                escape(&entry.first_link),
                escape(&entry.title),
                entry.changed,
            ));
            for term in &entry.terms {
                out.push_str(&format!("    <category term=\"{}\"/>\n", escape(term)));
            }
            out.push_str(&format!(
                "    <summary>{}Record {}, dated {date}.</summary>\n  </entry>\n",
                if entry.line.is_empty() {
                    String::new()
                } else {
                    format!("{} ", escape(&entry.line))
                },
                escape(id)
            ));
        }
        out.push_str("</feed>\n");
        out
    }
}

/// Text made safe for XML. Characters XML cannot hold at all are dropped.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' | '\r' => out.push(ch),
            c if c < ' ' || c == '\u{fffe}' || c == '\u{ffff}' => {}
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{self, tests::GOOD};
    use roxmltree::{Document, Node};

    const ATOM: &str = "http://www.w3.org/2005/Atom";

    fn record(id: &str, date: &str, added: Option<&str>) -> Record {
        let mut record = record::parse(GOOD).unwrap();
        record.id = id.into();
        record.date = Date::parse(date).unwrap();
        record.disclosed = record.date;
        record.added = added.map(|day| Date::parse(day).unwrap());
        record
    }

    fn feed(records: &[Record]) -> String {
        let mut feed = Feed::default();
        for record in records {
            feed.push(record);
        }
        feed.finish()
    }

    fn children<'a>(node: Node<'a, 'a>, name: &'a str) -> Vec<Node<'a, 'a>> {
        node.children()
            .filter(|child| child.has_tag_name((ATOM, name)))
            .collect()
    }

    fn text<'a>(node: Node<'a, 'a>, name: &'a str) -> &'a str {
        let found = children(node, name);
        assert_eq!(found.len(), 1, "one {name}");
        found[0].text().unwrap()
    }

    fn assert_time(value: &str) {
        let (day, rest) = value.split_at(10);
        Date::parse(day).unwrap();
        assert_eq!(rest, "T00:00:00Z");
    }

    /// The elements RFC 4287 requires of a feed and of each entry.
    fn assert_valid(xml: &str) -> Vec<String> {
        let document = Document::parse(xml).unwrap();
        let root = document.root_element();
        assert!(root.has_tag_name((ATOM, "feed")));
        assert!(!text(root, "title").is_empty());
        assert!(text(root, "id").starts_with("https://"));
        assert_time(text(root, "updated"));
        assert_eq!(children(root, "author").len(), 1);
        assert!(children(root, "link")
            .iter()
            .any(|link| link.attribute("rel") == Some("self")));
        let mut ids = Vec::new();
        for entry in children(root, "entry") {
            assert!(!text(entry, "title").is_empty());
            assert_time(text(entry, "updated"));
            assert_time(text(entry, "published"));
            assert!(text(entry, "updated") <= text(root, "updated"));
            assert!(children(entry, "link")[0].attribute("href").is_some());
            assert!(children(entry, "category")
                .iter()
                .all(|c| c.attribute("term").is_some()));
            ids.push(text(entry, "id").to_string());
        }
        let unique: std::collections::BTreeSet<&String> = ids.iter().collect();
        assert_eq!(unique.len(), ids.len());
        ids
    }

    #[test]
    fn entries_are_newest_added_first_then_newest_dated() {
        let xml = feed(&[
            record("a-old-added-late", "2026-01-01", Some("2026-12-28")),
            record("b-new-added-early", "2026-11-01", Some("2026-12-26")),
            record("c-same-day", "2026-11-02", Some("2026-12-26")),
            record("d-no-added", "2026-12-27", None),
        ]);
        let ids = assert_valid(&xml);
        let order: Vec<&str> = ids
            .iter()
            .map(|id| id.rsplit('/').next().unwrap())
            .collect();
        assert_eq!(
            order,
            [
                "a-old-added-late.md",
                "d-no-added.md",
                "c-same-day.md",
                "b-new-added-early.md"
            ]
        );
    }

    #[test]
    fn only_the_newest_hundred_are_kept() {
        let records: Vec<Record> = (0..ENTRIES + 5)
            .map(|n| record(&format!("r{n:03}"), "2026-11-27", Some("2026-12-26")))
            .collect();
        let ids = assert_valid(&feed(&records));
        assert_eq!(ids.len(), ENTRIES);
        assert!(ids[0].ends_with("r104.md"));
        assert!(ids.last().unwrap().ends_with("r005.md"));
    }

    #[test]
    fn hostile_text_is_escaped_and_free_fields_only_are_written() {
        let mut hostile = record("x", "2026-11-27", None);
        hostile.title = "a < b & \"c\" 'd' > e\u{1}".into();
        let xml = feed(&[hostile]);
        assert_valid(&xml);
        let document = Document::parse(&xml).unwrap();
        let entry = children(document.root_element(), "entry")[0];
        assert_eq!(text(entry, "title"), "a < b & \"c\" 'd' > e");
        assert!(!xml.contains("First line."), "no summary of the record");
        assert!(!xml.contains(&"0".repeat(64)), "no file hash");
    }

    #[test]
    fn a_withdrawal_is_marked_and_moves_the_entry_forward() {
        let mut withdrawn = record("w", "2026-11-27", Some("2026-12-26"));
        withdrawn.withdrawn = true;
        withdrawn.withdrawn_on = Some(Date::parse("2026-12-30").unwrap());
        withdrawn.disputed = true;
        let xml = feed(&[withdrawn]);
        assert_valid(&xml);
        assert!(xml.contains("<category term=\"withdrawn\"/>"));
        assert!(xml.contains("<category term=\"disputed\"/>"));
        assert!(xml.contains("<updated>2026-12-30T00:00:00Z</updated>"));
        assert!(xml.contains("<published>2026-12-26T00:00:00Z</published>"));
    }

    #[test]
    fn an_empty_archive_gives_a_valid_empty_feed() {
        let xml = feed(&[]);
        assert!(assert_valid(&xml).is_empty());
        assert!(xml.contains("1970-01-01T00:00:00Z"));
    }

    #[test]
    fn the_same_records_give_the_same_bytes() {
        let records = [record("x", "2026-11-27", None)];
        assert_eq!(feed(&records), feed(&records));
    }
}
