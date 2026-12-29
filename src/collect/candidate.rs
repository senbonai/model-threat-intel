//! A candidate record: what an adapter found, graded, and rendered as a record
//! file. Nothing here reads the network. Fields the source does not give stay
//! at the schema's own "unknown" value, and the reason is noted on the candidate.

use std::collections::{BTreeMap, BTreeSet};

use crate::date::{stamp_on, Date};
use crate::generate::{self, Overrides};
use crate::migrate::{self, Advisory, Inputs};
use crate::record;
use crate::record::{Affected, Source, Subject};

pub const RUNTIME: &str = "runtime-vulnerability";
pub const MALICIOUS: &str = "malicious-model";
pub const SKILL: &str = "malicious-skill";
/// A tool (skill, MCP server or plugin) that is malicious from its first release.
pub const TOOL: &str = "MT-TOOL-MALICIOUS";

/// One record the collector proposes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub kind: &'static str,
    /// The canonical source URL. The id is derived from it, so it stays stable.
    pub url: String,
    pub title: String,
    pub date: Date,
    pub categories: Vec<String>,
    pub layer: String,
    pub severity: String,
    pub confidence: char,
    pub poc: bool,
    pub disputed: bool,
    pub subjects: Vec<Subject>,
    pub affected: Vec<Affected>,
    pub sources: Vec<Source>,
    pub summary: String,
    /// CVE and GHSA ids the candidate names, used to spot duplicates.
    pub advisory_ids: Vec<String>,
    /// Fields the source did not state, which the collector filled with a default.
    pub defaulted: Vec<String>,
}

/// The grade from the source's own metadata. A is a primary source with
/// reproducible detail, B is any other primary (vendor) source, and C is a
/// second-hand source. The collector never grades D; an operator does that.
pub fn grade(primary: bool, reproducible: bool) -> char {
    match (primary, reproducible) {
        (true, true) => 'A',
        (true, false) => 'B',
        (false, _) => 'C',
    }
}

/// A reference counts as reproducible detail when it links a commit or a pull request.
pub fn is_reproducible_reference(url: &str) -> bool {
    url.starts_with("https://github.com/") && (url.contains("/commit/") || url.contains("/pull/"))
}

/// The record id: the date, a hyphen, then the source URL as lowercase
/// letters and digits joined by hyphens. The same URL always gives the same id.
pub fn id_for(date: Date, url: &str) -> String {
    let without_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    let mut slug = String::new();
    for ch in without_scheme.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let mut slug: String = slug.chars().take(90).collect();
    while slug.ends_with('-') {
        slug.pop();
    }
    format!("{date}-{slug}")
}

/// Collapses whitespace, and cuts a title to the 200 character limit.
pub fn one_line(text: &str, max: usize) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.chars().take(max).collect()
}

/// Maps a GitHub or OSV severity word to the schema's scale. `None` means the
/// source gave no usable severity, so the candidate cannot be written.
pub fn severity_word(text: &str) -> Option<&'static str> {
    match text.trim().to_ascii_lowercase().as_str() {
        "low" => Some("low"),
        "moderate" | "medium" => Some("medium"),
        "high" => Some("high"),
        "critical" => Some("critical"),
        _ => None,
    }
}

/// Keyword rules that suggest runner categories from an advisory summary.
/// Words are matched whole, so "dos" does not match "dosage". The rules are a
/// suggestion; the pull request shows them and an operator can change them.
pub fn runtime_categories(summary: &str) -> Vec<&'static str> {
    let padded = format!(
        " {} ",
        summary
            .to_ascii_lowercase()
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    );
    let rules: [(&str, &[&str]); 4] = [
        (
            "MT-RUNNER-EXPOSURE",
            &[
                "unauthenticated",
                "without authentication",
                "no authentication",
                "missing authentication",
                "authentication bypass",
                "unauthorized access",
                "exposed",
            ],
        ),
        (
            "MT-RUNNER-EXEC",
            &[
                "remote code execution",
                "code execution",
                "command injection",
                "arbitrary code",
                "template injection",
                "sandbox escape",
                "rce",
            ],
        ),
        (
            "MT-RUNNER-UPDATE",
            &["update", "updater", "installer", "installation"],
        ),
        (
            "MT-RUNNER-MEMORY",
            &[
                "overflow",
                "out of bounds",
                "use after free",
                "double free",
                "memory",
                "heap",
                "denial of service",
                "null pointer",
            ],
        ),
    ];
    rules
        .iter()
        .filter(|(_, phrases)| phrases.iter().any(|p| padded.contains(&format!(" {p} "))))
        .map(|(id, _)| *id)
        .collect()
}

/// The layer a runtime product sits in, from its name.
pub fn runtime_layer(product: &str) -> &'static str {
    match product.to_ascii_lowercase().as_str() {
        "llama.cpp" | "ollama" | "vllm" | "transformers" => "runner",
        "safetensors" | "gguf" => "file",
        _ => "other",
    }
}

/// A TOML basic string, with quotes and control characters escaped.
pub fn toml_string(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 || c == '\u{7f}' => {
                out.push_str(&format!("\\u{:04X}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A new record as the collection writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
    pub id: String,
    pub public: String,
    pub private: String,
}

impl Candidate {
    /// The record's slug, which no record in `taken` already has, its public file and its
    /// private half.
    pub fn publish(
        &self,
        taken: &BTreeSet<String>,
        today: Date,
        advisories: BTreeMap<String, Advisory>,
    ) -> Result<Published, String> {
        let old = self.render(today);
        let id = generate::unique(&generate::slug(&record::parse(&old)?), taken);
        let overrides = Overrides::default();
        let at = record::parse_stamp(&stamp_on(today)?)?;
        let inputs = Inputs {
            advisories,
            note: Some("Added by the daily collection.".to_string()),
            ..Inputs::default()
        };
        let mut split = migrate::split(&old, &id, &at, &inputs, &overrides, Vec::new())?;
        split.record.aliases.clear();
        split.record.detected_at = Some(at);
        Ok(Published {
            id,
            public: generate::render(&split.record),
            private: split
                .private
                .lines()
                .map(|line| {
                    if line.starts_with("aliases = ") {
                        "aliases = []\n".to_string()
                    } else {
                        format!("{line}\n")
                    }
                })
                .collect(),
        })
    }

    /// Renders the record file. `today` is the day the status was last looked at.
    pub fn render(&self, today: Date) -> String {
        let id = id_for(self.date, &self.url);
        let categories = self
            .categories
            .iter()
            .map(|c| toml_string(c))
            .collect::<Vec<_>>()
            .join(", ");
        let mut out = String::new();
        out.push_str("+++\n");
        out.push_str(&format!("id = {}\n", toml_string(&id)));
        out.push_str(&format!("kind = {}\n", toml_string(self.kind)));
        out.push_str(&format!("title = {}\n", toml_string(&self.title)));
        out.push_str(&format!("date = {}\n", self.date));
        out.push_str("date_precision = \"day\"\n");
        out.push_str(&format!("disclosed = {}\n", self.date));
        out.push_str(&format!("added = {today}\n"));
        out.push_str(&format!("category = [{categories}]\n"));
        out.push_str(&format!("layer = {}\n", toml_string(&self.layer)));
        out.push_str(&format!("severity = {}\n", toml_string(&self.severity)));
        out.push_str(&format!("confidence = \"{}\"\n", self.confidence));
        out.push_str("real_harm = \"unknown\"\n");
        out.push_str(&format!("poc = {}\n", self.poc));
        out.push_str("status = \"unknown\"\n");
        out.push_str(&format!("status_checked = {today}\n"));
        out.push_str(&format!("disputed = {}\n", self.disputed));
        for subject in &self.subjects {
            out.push_str("\n[[subjects]]\n");
            out.push_str(&format!("hub = {}\n", toml_string(&subject.hub)));
            out.push_str(&format!("repo = {}\n", toml_string(&subject.repo)));
            out.push_str("revision = \"\"\n");
            out.push_str("files = []\n");
        }
        for affected in &self.affected {
            let ids = affected
                .ids
                .iter()
                .map(|i| toml_string(i))
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str("\n[[affected]]\n");
            out.push_str(&format!("product = {}\n", toml_string(&affected.product)));
            out.push_str(&format!("versions = {}\n", toml_string(&affected.versions)));
            out.push_str(&format!("fixed = {}\n", toml_string(&affected.fixed)));
            out.push_str(&format!("ids = [{ids}]\n"));
        }
        for source in &self.sources {
            out.push_str("\n[[sources]]\n");
            out.push_str(&format!("url = {}\n", toml_string(&source.url)));
            out.push_str(&format!("publisher = {}\n", toml_string(&source.publisher)));
            out.push_str(&format!("published = {}\n", source.published));
            out.push_str(&format!("primary = {}\n", source.primary));
        }
        out.push_str("+++\n\n## Summary\n");
        out.push_str(&one_line(&self.summary, 2000));
        out.push('\n');
        if self.confidence == 'C' || self.confidence == 'D' || self.disputed {
            out.push_str(
                "\n> Warning: this record rests on a second-hand or disputed source. \
                 An operator has not yet checked the primary source.\n",
            );
        }
        out.push_str("\n## Sources\n\n");
        for source in &self.sources {
            out.push_str(&format!("- {}: {}\n", source.publisher, source.url));
        }
        out.push_str("\n## Corrections\n\nNone yet.\n");
        out
    }
}

/// What a record says for the versions of a package that is malicious in all of them.
pub const EVERY_VERSION: &str = "all versions";

/// A package and the version a source names as malicious.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedTool {
    /// The registry the package is published to, as the record names it (`npm`, `pypi`).
    pub hub: String,
    pub package: String,
    pub version: String,
}

/// How many words either side of a `name@version` pair a registry may be named in.
const REGISTRY_WINDOW: usize = 8;

/// Registry names that stand alone as a word.
const REGISTRY_WORDS: [(&str, &str); 5] = [
    ("npm", "npm"),
    ("pypi", "pypi"),
    ("crates.io", "crates.io"),
    ("rubygems", "rubygems"),
    ("nuget", "nuget"),
];

/// Registry sites that appear inside a link.
const REGISTRY_LINKS: [(&str, &str); 5] = [
    ("npmjs.com/", "npm"),
    ("pypi.org/", "pypi"),
    ("crates.io/crates/", "crates.io"),
    ("rubygems.org/", "rubygems"),
    ("nuget.org/", "nuget"),
];

/// The registry a word or a link names, when it names one.
fn registry_of(word: &str) -> Option<&'static str> {
    let lower = word.to_ascii_lowercase();
    let bare = lower.trim_end_matches(['.', ':', '!', '?']);
    REGISTRY_WORDS
        .iter()
        .find(|(name, _)| bare == *name)
        .or_else(|| REGISTRY_LINKS.iter().find(|(link, _)| lower.contains(link)))
        .map(|(_, hub)| *hub)
}

/// The words of a text, with the punctuation a list or a quote puts around them removed.
fn split_words(text: &str) -> Vec<&str> {
    text.split(|c: char| c.is_whitespace() || "\"'()<>[]{},;".contains(c))
        .collect()
}

/// The name and version of a `name@version` word, when the word is one.
fn pair_of(word: &str) -> Option<(String, String)> {
    let word = word.trim_end_matches(['.', ':', '!', '?']);
    let (name, version) = word.rsplit_once('@')?;
    (is_package_name(name) && is_version(version)).then(|| (name.to_string(), version.to_string()))
}

/// The malicious tool a text names, and the registry the text names it in. The
/// text has to say the package is malicious, malware or a backdoor, because a
/// write-up of a flaw that names a version is a vulnerability. It has to name
/// exactly one `name@version` pair, and exactly one registry within a few words
/// of that pair, or by a link to a registry page. A registry that is not in the
/// text is not guessed: the answer is `None`, and the item stays a lead.
pub fn malicious_tool(text: &str) -> Option<NamedTool> {
    let lower = text.to_ascii_lowercase();
    if !(lower.contains("malicious") || lower.contains("malware") || lower.contains("backdoor")) {
        return None;
    }
    let words = split_words(text);
    let mut pairs: Vec<(usize, String, String)> = Vec::new();
    for (at, word) in words.iter().enumerate() {
        if let Some((name, version)) = pair_of(word) {
            if !pairs.iter().any(|(_, n, v)| *n == name && *v == version) {
                pairs.push((at, name, version));
            }
        }
    }
    if pairs.len() != 1 {
        return None;
    }
    let (at, package, version) = pairs.pop()?;
    let from = at.saturating_sub(REGISTRY_WINDOW);
    let to = (at + REGISTRY_WINDOW + 1).min(words.len());
    let mut registries: Vec<&str> = words[from..to]
        .iter()
        .filter_map(|word| registry_of(word))
        .collect();
    registries.sort_unstable();
    registries.dedup();
    match registries.as_slice() {
        [hub] => Some(NamedTool {
            hub: (*hub).to_string(),
            package,
            version,
        }),
        _ => None,
    }
}

/// A package name: letters, digits and the separators registries allow, with a letter in it.
fn is_package_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./@".contains(c))
        && name.chars().any(|c| c.is_ascii_alphabetic())
}

/// A plain three part version such as `1.2.3`.
pub fn is_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// The candidate for a tool a source names with its version. The source is the
/// publisher's own write-up or the advisory itself, so the record is graded B.
pub fn tool_candidate(
    tool: NamedTool,
    url: &str,
    title: &str,
    date: Date,
    publisher: &str,
) -> Candidate {
    Candidate {
        kind: SKILL,
        url: url.to_string(),
        title: one_line(title, 200),
        date,
        categories: vec![TOOL.to_string()],
        layer: "other".to_string(),
        severity: "high".to_string(),
        confidence: grade(true, false),
        poc: false,
        disputed: false,
        subjects: vec![Subject {
            hub: tool.hub,
            repo: tool.package.clone(),
            revision: String::new(),
            files: Vec::new(),
        }],
        affected: vec![Affected {
            product: tool.package.clone(),
            versions: tool.version.clone(),
            fixed: String::new(),
            ids: Vec::new(),
        }],
        sources: vec![Source {
            url: url.to_string(),
            publisher: publisher.to_string(),
            published: date,
            primary: true,
            analyst: None,
        }],
        summary: if tool.version == EVERY_VERSION {
            format!(
                "{publisher} names every version of the package {} as malicious.",
                tool.package
            )
        } else {
            format!(
                "{publisher} names the package {} at version {} as malicious.",
                tool.package, tool.version
            )
        },
        advisory_ids: Vec::new(),
        defaulted: Vec::new(),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::record;

    fn day(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    pub(crate) fn sample(kind: &'static str, confidence: char) -> Candidate {
        Candidate {
            kind,
            url: "https://github.com/ggml-org/llama.cpp/security/advisories/GHSA-3p4r-fq3f-q74v"
                .into(),
            title: "Heap \"overflow\" in a parser".into(),
            date: day("2026-03-12"),
            categories: vec!["MT-RUNNER-MEMORY".into()],
            layer: "runner".into(),
            severity: "high".into(),
            confidence,
            poc: false,
            disputed: false,
            subjects: vec![],
            affected: vec![Affected {
                product: "llama.cpp".into(),
                versions: "<= b8145".into(),
                fixed: String::new(),
                ids: vec!["GHSA-3p4r-fq3f-q74v".into()],
            }],
            sources: vec![Source {
                url:
                    "https://github.com/ggml-org/llama.cpp/security/advisories/GHSA-3p4r-fq3f-q74v"
                        .into(),
                publisher: "GitHub Security Advisories".into(),
                published: day("2026-03-12"),
                primary: true,
                analyst: None,
            }],
            summary: "A heap overflow.\n  Second line.".into(),
            advisory_ids: vec!["GHSA-3p4r-fq3f-q74v".into()],
            defaulted: vec![],
        }
    }

    #[test]
    fn the_grade_follows_source_and_detail() {
        assert_eq!(grade(true, true), 'A');
        assert_eq!(grade(true, false), 'B');
        assert_eq!(grade(false, true), 'C');
        assert_eq!(grade(false, false), 'C');
    }

    #[test]
    fn a_commit_or_pull_reference_on_github_is_reproducible() {
        assert!(is_reproducible_reference(
            "https://github.com/huggingface/transformers/pull/50927"
        ));
        assert!(is_reproducible_reference(
            "https://github.com/x/y/commit/abc123"
        ));
        assert!(!is_reproducible_reference("https://example.org/commit/abc"));
        assert!(!is_reproducible_reference(
            "https://github.com/x/y/issues/1"
        ));
    }

    #[test]
    fn the_id_is_the_date_and_a_stable_slug_of_the_url() {
        let url = "https://github.com/advisories/GHSA-wm65-64rq-rh8r";
        let id = id_for(day("2026-12-06"), url);
        assert_eq!(id, "2026-12-06-github-com-advisories-ghsa-wm65-64rq-rh8r");
        assert_eq!(id, id_for(day("2026-12-06"), url));
        assert_ne!(
            id,
            id_for(
                day("2026-12-06"),
                "https://github.com/advisories/GHSA-other"
            )
        );
        assert!(record_id_shape_ok(&id));
    }

    fn record_id_shape_ok(id: &str) -> bool {
        id.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }

    #[test]
    fn a_long_or_odd_url_gives_a_bounded_id_with_no_trailing_hyphen() {
        let long = format!("https://example.org/{}/", "ab/".repeat(80));
        let id = id_for(day("2026-01-02"), &long);
        assert!(id.len() <= 11 + 90, "{}", id.len());
        assert!(!id.ends_with('-'));
        assert_eq!(
            id_for(day("2026-01-02"), "ftp://x.y/"),
            "2026-01-02-ftp-x-y"
        );
        assert!(id_for(day("2026-01-02"), "http://a.b/c").ends_with("a-b-c"));
    }

    #[test]
    fn severities_map_to_the_schema_scale() {
        assert_eq!(severity_word("Moderate"), Some("medium"));
        assert_eq!(severity_word("critical"), Some("critical"));
        assert_eq!(severity_word(" HIGH "), Some("high"));
        assert_eq!(severity_word("low"), Some("low"));
        assert_eq!(severity_word("unknown"), None);
    }

    #[test]
    fn keyword_rules_match_whole_words_only() {
        assert_eq!(
            runtime_categories("Heap Buffer Overflow in mem_size"),
            vec!["MT-RUNNER-MEMORY"]
        );
        assert_eq!(
            runtime_categories("Remote Code Execution via template"),
            vec!["MT-RUNNER-EXEC"]
        );
        assert_eq!(
            runtime_categories("Unauthenticated access to the API"),
            vec!["MT-RUNNER-EXPOSURE"]
        );
        assert_eq!(
            runtime_categories("Unsafe update of the installer"),
            vec!["MT-RUNNER-UPDATE"]
        );
        assert!(runtime_categories("A dosage table for the docs").is_empty());
        assert!(runtime_categories("Unrelated wording").is_empty());
    }

    #[test]
    fn layers_follow_the_product() {
        assert_eq!(runtime_layer("llama.cpp"), "runner");
        assert_eq!(runtime_layer("GGUF"), "file");
        assert_eq!(runtime_layer("picklescan"), "other");
    }

    #[test]
    fn toml_strings_escape_quotes_backslashes_and_controls() {
        assert_eq!(toml_string("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(toml_string("x\u{1}y"), "\"x\\u0001y\"");
        assert_eq!(toml_string("plain"), "\"plain\"");
    }

    #[test]
    fn a_rendered_candidate_parses_and_validates() {
        let text = sample(RUNTIME, 'B').render(day("2026-12-25"));
        let rec = record::parse(&text).unwrap();
        assert_eq!(rec.id, id_for(day("2026-03-12"), &sample(RUNTIME, 'B').url));
        assert_eq!(rec.summary(), "A heap overflow. Second line.");
        assert_eq!(rec.status, "unknown");
        assert!(!text.contains("Warning"));
    }

    #[test]
    fn a_candidate_never_names_an_analyst_or_a_ticket() {
        for grade in ['A', 'B', 'C'] {
            let text = sample(RUNTIME, grade).render(day("2026-12-25"));
            assert!(!text.contains("analyst"), "grade {grade}");
            assert!(!text.contains("ticket"), "grade {grade}");
        }
    }

    #[test]
    fn a_registry_named_next_to_the_pair_gives_the_hub() {
        let npm = malicious_tool("Malicious npm package mcp-evil@1.0.0 steals keys").unwrap();
        assert_eq!(
            (npm.hub.as_str(), npm.package.as_str(), npm.version.as_str()),
            ("npm", "mcp-evil", "1.0.0")
        );
        let pypi = malicious_tool("Malicious mcp-evil@1.0.0 on PyPI steals keys").unwrap();
        assert_eq!(pypi.hub, "pypi");
        let link =
            malicious_tool("Malicious mcp-evil@1.0.0 see https://www.npmjs.com/package/mcp-evil")
                .unwrap();
        assert_eq!(link.hub, "npm");
        let crates =
            malicious_tool("Malicious crates.io crate mcp-evil@1.0.0 wipes files").unwrap();
        assert_eq!(crates.hub, "crates.io");
    }

    #[test]
    fn a_registry_must_be_named_once_and_near_the_pair() {
        assert_eq!(
            malicious_tool("Malicious mcp-evil@1.0.0 steals keys"),
            None,
            "no registry"
        );
        assert_eq!(
            malicious_tool("Malicious mcp-evil@1.0.0 on npm and on PyPI"),
            None,
            "two registries"
        );
        let far = format!("Malicious mcp-evil@1.0.0 {} npm", "word ".repeat(12));
        assert_eq!(malicious_tool(&far), None, "a registry far from the pair");
    }

    #[test]
    fn a_text_without_one_clear_name_and_version_names_no_tool() {
        for text in [
            "Malicious npm package ops@example.com",
            "Malicious npm mcp-a@1.0.0 and mcp-b@2.0.0",
            "Malicious npm mcp-a@1.2",
            "Malicious npm mcp-a@v1.2.3",
            "Malicious npm mcp-a@1..3",
            "Malicious npm @1.2.3",
            "Malicious npm 123@1.2.3",
            "Malicious npm mcp a!@1.2.3",
        ] {
            assert_eq!(malicious_tool(text), None, "{text}");
        }
    }

    #[test]
    fn a_repeated_pair_is_one_pair_and_a_scoped_name_keeps_its_scope() {
        let tool = malicious_tool("Malicious npm mcp-x@1.0.0 again mcp-x@1.0.0").unwrap();
        assert_eq!(
            (tool.package.as_str(), tool.version.as_str()),
            ("mcp-x", "1.0.0")
        );
        let scoped = malicious_tool("Malicious npm @scope/mcp-tool@2.0.10.").unwrap();
        assert_eq!(scoped.package, "@scope/mcp-tool");
        assert_eq!(scoped.version, "2.0.10");
    }

    #[test]
    fn a_pair_counts_as_a_malicious_tool_only_when_the_text_says_so() {
        assert!(malicious_tool("Malicious npm package mcp-evil@1.0.0 steals keys").is_some());
        assert!(malicious_tool("Malware found in npm package mcp-evil@1.0.0").is_some());
        assert_eq!(
            malicious_tool("Prompt injection flaw in npm package mcp-proxy@2.1.0"),
            None
        );
        assert_eq!(
            malicious_tool("Malicious code in npm mcp-a@1.0.0 and mcp-b@1.0.0"),
            None
        );
    }

    #[test]
    fn a_tool_candidate_renders_as_a_graded_b_malicious_skill_that_validates() {
        let tool = NamedTool {
            hub: "npm".into(),
            package: "mcp-evil".into(),
            version: "1.0.0".into(),
        };
        let c = tool_candidate(
            tool,
            "https://vendor.example/post",
            "Malicious MCP server mcp-evil",
            day("2026-12-20"),
            "Snyk",
        );
        assert_eq!(c.kind, SKILL);
        assert_eq!(c.confidence, 'B');
        let text = c.render(day("2026-12-26"));
        assert!(text.contains("category = [\"MT-TOOL-MALICIOUS\"]"));
        assert!(text.contains("[[subjects]]\nhub = \"npm\"\nrepo = \"mcp-evil\""));
        assert!(text.contains("product = \"mcp-evil\"\nversions = \"1.0.0\""));
        let rec = record::parse(&text).unwrap();
        let taxonomy =
            crate::taxonomy::Taxonomy::parse(include_str!("../../taxonomy/categories.toml"))
                .unwrap();
        let problems = crate::validate::check(
            &rec,
            &id_for(c.date, &c.url),
            &c.date.month_folder(),
            &taxonomy,
            &text,
        );
        assert!(problems.is_empty(), "{problems:?}");
    }

    #[test]
    fn a_second_hand_candidate_gets_the_warning_line() {
        let mut c = sample(RUNTIME, 'C');
        c.disputed = true;
        let text = c.render(day("2026-12-25"));
        assert!(text.contains("> Warning:"));
        let mut d = sample(RUNTIME, 'B');
        d.disputed = true;
        assert!(d.render(day("2026-12-25")).contains("> Warning:"));
    }

    #[test]
    fn a_candidate_with_subjects_renders_them() {
        let mut c = sample(MALICIOUS, 'B');
        c.subjects = vec![Subject {
            hub: "huggingface".into(),
            repo: "owner/name".into(),
            revision: String::new(),
            files: vec![],
        }];
        let text = c.render(day("2026-12-25"));
        assert!(text.contains("repo = \"owner/name\""));
        assert!(text.contains("files = []"));
    }
}
