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

/// Reads every `<item>` of an RSS 2.0 document.
pub fn items(xml: &str) -> Vec<Post> {
    let mut out: Vec<Post> = Vec::new();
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
        out.push(Post {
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
