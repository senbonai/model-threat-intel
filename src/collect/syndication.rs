//! The shared reader for syndication feeds. Every feed source reads its
//! answer through here, so a post has the same fields whichever feed it came
//! from, and the same rule decides what an empty or odd feed means. Only the
//! fields a post needs are kept: title, link, publication date and the text.
//! The text is never copied into a record as it is.

use crate::date::Date;

/// One post of a feed, with its text fields decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Post {
    pub title: String,
    pub link: String,
    pub pub_date: String,
    pub text: String,
}

/// The publication day of a post, read from RFC 2822 (RSS) or from an ISO 8601
/// timestamp (Atom), or `None` when neither reads.
pub fn published(post: &Post) -> Option<Date> {
    let text = post.pub_date.trim();
    if text.as_bytes().get(4) == Some(&b'-') {
        Date::parse(text.get(..10)?).ok()
    } else {
        let zone = text
            .strip_suffix(" GMT")
            .map(|rest| format!("{rest} +0000"));
        Date::parse_rfc2822(zone.as_deref().unwrap_or(text))
    }
}

/// The posts of a feed: the `<item>` elements of an RSS 2.0 document, or the
/// `<entry>` elements of an Atom one. A document with neither has no posts.
pub fn items(xml: &str) -> Vec<Post> {
    if xml.contains("<entry>") || xml.contains("<entry ") {
        blocks(xml, "entry").into_iter().map(atom_post).collect()
    } else {
        blocks(xml, "item").into_iter().map(rss_post).collect()
    }
}

fn rss_post(block: &str) -> Post {
    let text = [
        element(block, "description"),
        element(block, "content:encoded"),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    Post {
        title: element(block, "title").unwrap_or_default(),
        link: element(block, "link").unwrap_or_default(),
        pub_date: element(block, "pubDate").unwrap_or_default(),
        text,
    }
}

fn atom_post(block: &str) -> Post {
    let text = [element(block, "summary"), element(block, "content")]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    Post {
        title: element(block, "title").unwrap_or_default(),
        link: atom_link(block).unwrap_or_default(),
        pub_date: element(block, "published")
            .or_else(|| element(block, "updated"))
            .unwrap_or_default(),
        text,
    }
}

/// Every complete `<tag>` or `<tag ...>` element of a document, from its open
/// tag to its close tag. An element that never closes is left out.
fn blocks<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let close = format!("</{tag}>");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = [format!("<{tag}>"), format!("<{tag} ")]
        .iter()
        .filter_map(|open| rest.find(open.as_str()))
        .min()
    {
        let after = &rest[start..];
        let Some(end) = after.find(&close) else {
            break;
        };
        out.push(&after[..end]);
        rest = &after[end + close.len()..];
    }
    out
}

/// The decoded text of the first `<name>` or `<name ...>` element in `block`, or `None`.
fn element(block: &str, name: &str) -> Option<String> {
    let at = [format!("<{name}>"), format!("<{name} ")]
        .iter()
        .filter_map(|open| block.find(open.as_str()))
        .min()?;
    let start = at + block[at..].find('>')? + 1;
    let close = format!("</{name}>");
    let end = block[start..].find(&close)? + start;
    Some(decode(&block[start..end]))
}

/// The address of an Atom entry: its alternate link, or the first link given.
fn atom_link(block: &str) -> Option<String> {
    let mut rest = block;
    let mut first = None;
    while let Some(at) = rest.find("<link ") {
        let tag_onwards = &rest[at..];
        let tag = &tag_onwards[..tag_onwards.find('>')? + 1];
        if let Some(href) = attribute(tag, "href") {
            match attribute(tag, "rel").as_deref() {
                None | Some("alternate") => return Some(href),
                _ => {
                    first.get_or_insert(href);
                }
            }
        }
        rest = &tag_onwards[tag.len()..];
    }
    first
}

/// The decoded value of one attribute in an open tag, or `None`.
pub fn attribute(tag: &str, name: &str) -> Option<String> {
    let open = format!("{name}=\"");
    let start = tag.find(&open)? + open.len();
    let end = tag[start..].find('"')? + start;
    Some(decode(&tag[start..end]))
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
    use super::*;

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

    #[test]
    fn atom_entries_read_their_alternate_link_and_their_dates() {
        let xml = "<feed><title>Blog</title><entry><title type=\"html\">MCP &amp; skills</title>\
            <link rel=\"self\" href=\"https://e.x/self\"/>\
            <link rel=\"alternate\" type=\"text/html\" href=\"https://e.x/post?a=1&amp;b=2\"/>\
            <published>2026-12-23T21:14:55Z</published><summary>A summary</summary></entry></feed>";
        let found = items(xml);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "MCP & skills");
        assert_eq!(found[0].link, "https://e.x/post?a=1&b=2");
        assert_eq!(found[0].pub_date, "2026-12-23T21:14:55Z");
        assert_eq!(found[0].text, "A summary");
    }

    #[test]
    fn an_atom_entry_without_an_alternate_link_takes_the_first_link_and_an_updated_date() {
        let xml = "<feed><entry><title>t</title><link href=\"https://e.x/only\"/><updated>2026-12-20T00:00:00Z</updated></entry></feed>";
        let found = items(xml);
        assert_eq!(found[0].link, "https://e.x/only");
        assert_eq!(found[0].pub_date, "2026-12-20T00:00:00Z");
        assert_eq!(found[0].text, "");
        let none = "<feed><entry><title>t</title><link rel=\"self\" href=\"https://e.x/s\"/></entry></feed>";
        assert_eq!(items(none)[0].link, "https://e.x/s");
        let bare = "<feed><entry><title>t</title><link>not a tag</link></entry></feed>";
        assert_eq!(items(bare)[0].link, "");
        let no_href = "<feed><entry><title>t</title><link rel=\"alternate\"></entry></feed>";
        assert_eq!(items(no_href)[0].link, "");
    }

    #[test]
    fn a_post_date_is_read_from_rfc2822_or_from_an_iso_timestamp() {
        let rss = Post {
            title: String::new(),
            link: String::new(),
            pub_date: "Wed, 16 Dec 2026 22:29:59 +0000".into(),
            text: String::new(),
        };
        assert_eq!(published(&rss).unwrap().to_string(), "2026-12-16");
        let atom = Post {
            pub_date: "2026-12-19T09:00:00Z".into(),
            ..rss.clone()
        };
        assert_eq!(published(&atom).unwrap().to_string(), "2026-12-19");
        let none = Post {
            pub_date: "soon".into(),
            ..rss
        };
        assert!(published(&none).is_none());
        let gmt = Post {
            pub_date: "Wed, 23 Dec 2026 04:00:00 GMT".into(),
            ..none
        };
        assert_eq!(published(&gmt).unwrap().to_string(), "2026-12-23");
    }
}
