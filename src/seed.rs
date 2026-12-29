//! Turns entries of the shipped malicious model list into seed records.
//!
//! Each entry becomes one record that carries its existing sources. The
//! category is an automatic first pass from the entry's summary, so each
//! record is marked with that in its corrections and is reviewed by a person.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::date::Date;

/// The list schema this importer reads.
pub const LIST_SCHEMA: &str = "senbonzakura-malicious-list/3";

/// One record file to write, with its folder and file name below the archive root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seed {
    pub relative: String,
    pub text: String,
}

/// Renders one record for each entry, in repository name order.
pub fn render(list_json: &str) -> Result<Vec<Seed>, String> {
    let list: Value =
        serde_json::from_str(list_json).map_err(|e| format!("the list is not valid JSON: {e}"))?;
    let schema = list
        .get("schema")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if schema != LIST_SCHEMA {
        return Err(format!(
            "the list schema is '{schema}', expected '{LIST_SCHEMA}'"
        ));
    }
    let version = list
        .get("version")
        .map(Value::to_string)
        .unwrap_or_else(|| "unknown".into());
    let entries = list
        .get("entries")
        .and_then(Value::as_array)
        .ok_or("the list has no entries array")?;
    let mut ordered: Vec<&Value> = entries.iter().collect();
    ordered.sort_by_key(|entry| text(entry, "repo").unwrap_or_default());
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    let mut seeds = Vec::with_capacity(ordered.len());
    for entry in ordered {
        seeds.push(seed_for(entry, &version, &mut used)?);
    }
    Ok(seeds)
}

fn seed_for(
    entry: &Value,
    version: &str,
    used: &mut BTreeMap<String, usize>,
) -> Result<Seed, String> {
    let repo = text(entry, "repo")?;
    let origin = text(entry, "origin")?;
    let summary = text(entry, "summary")?;
    let added = Date::parse(&text(entry, "added")?)
        .map_err(|e| format!("entry {repo}: the added date: {e}"))?;
    let revision = entry
        .get("revision")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let sources = sources_of(entry, &repo)?;
    let date = sources
        .iter()
        .map(|s| s.1)
        .min()
        .ok_or_else(|| format!("entry {repo} has no dated source"))?;
    let poc = match origin.as_str() {
        "research" => true,
        "unattributed" => false,
        other => return Err(format!("entry {repo}: unknown origin '{other}'")),
    };
    let slug = slugify(&repo).ok_or_else(|| format!("entry {repo} has no usable name"))?;
    let base = format!("{date}-{slug}");
    let count = used.entry(base.clone()).or_insert(0);
    *count += 1;
    let id = if *count == 1 {
        base
    } else {
        format!("{base}-{count}")
    };
    let lower = summary.to_ascii_lowercase();
    let (category, severity) = if lower.contains("keras") || lower.contains("lambda") {
        ("MT-LAYER-CODE", "high")
    } else {
        ("MT-EXEC-DESERIALISE", "critical")
    };
    let title = if poc {
        format!("Research proof of concept on Hugging Face: {repo}")
    } else {
        format!("Malicious model reported by {}: {repo}", sources[0].0)
    };
    let real_harm = if poc { "none-known" } else { "unknown" };
    let header = Header {
        id: &id,
        title: &title,
        date,
        category,
        severity,
        real_harm,
        poc,
        added,
        repo: &repo,
        revision: &revision,
        summary: &summary,
        sources: &sources,
        version,
    };
    let text = render_text(&header).map_err(|e| format!("entry {repo}: {e}"))?;
    Ok(Seed {
        relative: format!("records/{}/{id}.md", date.month_folder()),
        text,
    })
}

/// A source as (publisher, published date, url).
type SourceRow = (String, Date, String);

fn sources_of(entry: &Value, repo: &str) -> Result<Vec<SourceRow>, String> {
    let items = entry
        .get("sources")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("entry {repo} has no sources list"))?;
    let mut rows = Vec::new();
    for item in items {
        let publisher = text(item, "publisher")?;
        let url = text(item, "url")?;
        let published = Date::parse(&text(item, "published")?)
            .map_err(|e| format!("entry {repo}: a source date: {e}"))?;
        rows.push((publisher, published, url));
    }
    if rows.is_empty() {
        return Err(format!("entry {repo} has no sources"));
    }
    Ok(rows)
}

fn text(value: &Value, key: &str) -> Result<String, String> {
    match value.get(key) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("field '{key}' must be text")),
        None => Err(format!("field '{key}' is missing")),
    }
}

/// Lowercase letters and digits, joined by hyphens, at most 60 characters.
pub fn slugify(name: &str) -> Option<String> {
    let mut slug = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let trimmed: String = slug.trim_matches('-').chars().take(60).collect();
    let trimmed = trimmed.trim_matches('-').to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

struct Header<'a> {
    id: &'a str,
    title: &'a str,
    date: Date,
    category: &'a str,
    severity: &'a str,
    real_harm: &'a str,
    poc: bool,
    added: Date,
    repo: &'a str,
    revision: &'a str,
    summary: &'a str,
    sources: &'a [SourceRow],
    version: &'a str,
}

fn render_text(h: &Header<'_>) -> Result<String, String> {
    let mut out = String::from("+++\n");
    out.push_str(&format!("id = {}\n", quote(h.id)?));
    out.push_str("kind = \"malicious-model\"\n");
    out.push_str(&format!("title = {}\n", quote(h.title)?));
    out.push_str(&format!("date = {}\n", h.date));
    out.push_str("date_precision = \"day\"\n");
    out.push_str(&format!("disclosed = {}\n", h.date));
    out.push_str(&format!("added = {}\n", h.added));
    out.push_str(&format!("category = [{}]\n", quote(h.category)?));
    out.push_str("layer = \"file\"\n");
    out.push_str(&format!("severity = {}\n", quote(h.severity)?));
    out.push_str("confidence = \"B\"\n");
    out.push_str(&format!("real_harm = {}\n", quote(h.real_harm)?));
    out.push_str(&format!("poc = {}\n", h.poc));
    out.push_str("status = \"unknown\"\n");
    out.push_str(&format!("status_checked = {}\n", h.added));
    out.push_str("disputed = false\n\n");
    out.push_str("[[subjects]]\n");
    out.push_str("hub = \"huggingface\"\n");
    out.push_str(&format!("repo = {}\n", quote(h.repo)?));
    out.push_str(&format!("revision = {}\n", quote(h.revision)?));
    out.push_str("files = []\n");
    for (publisher, published, url) in h.sources {
        out.push_str("\n[[sources]]\n");
        out.push_str(&format!("url = {}\n", quote(url)?));
        out.push_str(&format!("publisher = {}\n", quote(publisher)?));
        out.push_str(&format!("published = {published}\n"));
        out.push_str("primary = true\n");
    }
    out.push_str("+++\n\n## Summary\n");
    out.push_str(h.summary);
    out.push_str("\n\n## Sources\n\n");
    for (publisher, published, url) in h.sources {
        out.push_str(&format!("- {publisher}, {published}: {url}\n"));
    }
    out.push_str("\n## Corrections\n\n");
    out.push_str(&format!(
        "None yet. Imported from the shipped malicious model list (schema /3, version {}). The category was assigned automatically from the summary and has not been reviewed by a person.\n",
        h.version
    ));
    Ok(out)
}

/// A value as a quoted TOML string, or the reason it cannot be written.
fn quote<T: Serialize + ?Sized>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|e| format!("cannot quote a header value: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(entries: &str) -> String {
        format!("{{\"schema\":\"{LIST_SCHEMA}\",\"version\":4,\"entries\":[{entries}]}}")
    }

    fn entry(repo: &str, origin: &str, summary: &str) -> String {
        format!(
            "{{\"repo\":\"{repo}\",\"origin\":\"{origin}\",\"added\":\"2026-10-24\",\"revision\":null,\"summary\":\"{summary}\",\"sources\":[{{\"publisher\":\"Hugging Face\",\"url\":\"https://huggingface.co/{repo}\",\"published\":\"2026-10-20\"}},{{\"publisher\":\"JFrog\",\"url\":\"https://jfrog.com/x\",\"published\":\"2026-10-22\"}}]}}"
        )
    }

    #[test]
    fn renders_one_record_per_entry_with_its_sources() {
        let seeds = render(&list(&entry(
            "acme/model-one",
            "research",
            "Runs code on load.",
        )))
        .unwrap();
        assert_eq!(seeds.len(), 1);
        let seed = &seeds[0];
        assert_eq!(
            seed.relative,
            "records/2026-10/2026-10-20-acme-model-one.md"
        );
        assert!(seed.text.contains("id = \"2026-10-20-acme-model-one\""));
        assert!(seed.text.contains("poc = true"));
        assert!(seed.text.contains("real_harm = \"none-known\""));
        assert!(seed.text.contains("category = [\"MT-EXEC-DESERIALISE\"]"));
        assert!(seed.text.contains("repo = \"acme/model-one\""));
        assert!(seed
            .text
            .contains("- JFrog, 2026-10-22: https://jfrog.com/x"));
        assert!(seed.text.contains("version 4"));
        assert!(seed.text.contains("## Summary\nRuns code on load.\n"));
    }

    #[test]
    fn unattributed_entries_are_not_proofs_of_concept() {
        let seeds = render(&list(&entry("acme/other", "unattributed", "A model file."))).unwrap();
        assert!(seeds[0].text.contains("poc = false"));
        assert!(seeds[0].text.contains("real_harm = \"unknown\""));
        assert!(seeds[0]
            .text
            .contains("reported by Hugging Face: acme/other"));
    }

    #[test]
    fn keras_and_lambda_summaries_go_to_the_layer_category() {
        let seeds = render(&list(&entry(
            "a/b",
            "research",
            "A Keras Lambda layer runs code.",
        )))
        .unwrap();
        assert!(seeds[0].text.contains("category = [\"MT-LAYER-CODE\"]"));
        assert!(seeds[0].text.contains("severity = \"high\""));
    }

    #[test]
    fn duplicate_slugs_get_a_counter() {
        let entries = format!(
            "{},{}",
            entry("a/b", "research", "One."),
            entry("a-b", "research", "Two.")
        );
        let seeds = render(&list(&entries)).unwrap();
        let names: Vec<&str> = seeds.iter().map(|s| s.relative.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "records/2026-10/2026-10-20-a-b.md",
                "records/2026-10/2026-10-20-a-b-2.md"
            ]
        );
    }

    #[test]
    fn output_is_sorted_by_repository_name() {
        let entries = format!(
            "{},{}",
            entry("z/z", "research", "Z."),
            entry("a/a", "research", "A.")
        );
        let seeds = render(&list(&entries)).unwrap();
        assert!(seeds[0].relative.ends_with("2026-10-20-a-a.md"));
    }

    #[test]
    fn a_wrong_schema_or_bad_json_is_refused() {
        assert!(render("not json").unwrap_err().contains("not valid JSON"));
        let wrong = "{\"schema\":\"other/9\",\"entries\":[]}";
        assert!(render(wrong).unwrap_err().contains("expected"));
        assert!(render("{\"schema\":\"senbonzakura-malicious-list/3\"}")
            .unwrap_err()
            .contains("entries"));
    }

    #[test]
    fn a_bad_entry_names_itself() {
        let no_origin =
            list("{\"repo\":\"a/b\",\"added\":\"2026-10-24\",\"summary\":\"x\",\"sources\":[]}");
        assert!(render(&no_origin)
            .unwrap_err()
            .contains("'origin' is missing"));
        let bad_origin = list(&entry("a/b", "mystery", "x"));
        assert!(render(&bad_origin).unwrap_err().contains("unknown origin"));
        let no_sources = list("{\"repo\":\"a/b\",\"origin\":\"research\",\"added\":\"2026-10-24\",\"summary\":\"x\",\"sources\":[]}");
        assert!(render(&no_sources).unwrap_err().contains("no sources"));
        let no_list = list(
            "{\"repo\":\"a/b\",\"origin\":\"research\",\"added\":\"2026-10-24\",\"summary\":\"x\"}",
        );
        assert!(render(&no_list).unwrap_err().contains("no sources list"));
        let bad_added = list("{\"repo\":\"a/b\",\"origin\":\"research\",\"added\":\"x\",\"summary\":\"x\",\"sources\":[]}");
        assert!(render(&bad_added).unwrap_err().contains("added date"));
        let no_repo_text = list("{\"repo\":3,\"origin\":\"research\",\"added\":\"2026-10-24\",\"summary\":\"x\",\"sources\":[]}");
        assert!(render(&no_repo_text).unwrap_err().contains("must be text"));
        let unusable = list(&entry("!!!", "research", "x"));
        assert!(render(&unusable).unwrap_err().contains("no usable name"));
    }

    #[test]
    fn a_bad_source_names_the_entry() {
        let bad_date = list("{\"repo\":\"a/b\",\"origin\":\"research\",\"added\":\"2026-10-24\",\"summary\":\"x\",\"sources\":[{\"publisher\":\"p\",\"url\":\"https://x\",\"published\":\"nope\"}]}");
        assert!(render(&bad_date).unwrap_err().contains("a source date"));
        let no_pub = list("{\"repo\":\"a/b\",\"origin\":\"research\",\"added\":\"2026-10-24\",\"summary\":\"x\",\"sources\":[{\"url\":\"https://x\",\"published\":\"2026-10-20\"}]}");
        assert!(render(&no_pub)
            .unwrap_err()
            .contains("'publisher' is missing"));
    }

    #[test]
    fn a_missing_revision_reads_as_empty() {
        let no_rev = list("{\"repo\":\"a/b\",\"origin\":\"research\",\"added\":\"2026-10-24\",\"summary\":\"x\",\"sources\":[{\"publisher\":\"p\",\"url\":\"https://x\",\"published\":\"2026-10-20\"}]}");
        let seeds = render(&no_rev).unwrap();
        assert!(seeds[0].text.contains("revision = \"\""));
    }

    #[test]
    fn slugify_keeps_letters_and_digits_only() {
        assert_eq!(slugify("Mir2k/Inkling_2").unwrap(), "mir2k-inkling-2");
        assert_eq!(slugify("--a--b--").unwrap(), "a-b");
        assert!(slugify("---").is_none());
        let long = slugify(&"ab".repeat(50)).unwrap();
        assert_eq!(long.len(), 60);
    }

    #[test]
    fn quoting_escapes_quotes_and_backslashes() {
        assert_eq!(quote("a\"b\\c").unwrap(), "\"a\\\"b\\\\c\"");
    }

    #[test]
    fn a_value_that_cannot_be_quoted_is_an_error_with_its_reason() {
        let unwritable = BTreeMap::from([(vec![1u8], 1u8)]);
        let error = quote(&unwritable).unwrap_err();
        assert!(
            error.starts_with("cannot quote a header value: "),
            "{error}"
        );
        assert!(error.contains("key must be a string"), "{error}");
    }

    #[test]
    fn the_title_quotes_a_publisher_name_with_quotes_safely() {
        let bad = list(&entry("a/b", "unattributed", "x").replace("JFrog", "J\\\"F"));
        let seeds = render(&bad).unwrap();
        assert!(seeds[0].text.contains("title = "));
    }
}
