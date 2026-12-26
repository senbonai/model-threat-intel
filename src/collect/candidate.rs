//! A candidate record: what an adapter found, graded, and rendered as a record
//! file. Nothing here reads the network. Fields the source does not give stay
//! at the schema's own "unknown" value, and the reason is noted on the candidate.

use crate::date::Date;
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

impl Candidate {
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

/// A package and the version a source names as malicious.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedTool {
    /// The registry the package is published to, as the record names it (`npm`, `pypi`).
    pub hub: String,
    pub package: String,
    pub version: String,
}

/// The one package and version a text names, written `name@version`. A text that
/// names no pair, or more than one distinct pair, gives `None`, because the
/// source does not say which package the tool is.
pub fn named_package_version(text: &str) -> Option<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for token in text.split(|c: char| c.is_whitespace() || "\"'()<>[]{},;".contains(c)) {
        let token = token.trim_end_matches(['.', ':', '!', '?']);
        let Some((name, version)) = token.rsplit_once('@') else {
            continue;
        };
        if !is_package_name(name) || !is_version(version) {
            continue;
        }
        let pair = (name.to_string(), version.to_string());
        if !found.contains(&pair) {
            found.push(pair);
        }
    }
    if found.len() == 1 {
        found.pop()
    } else {
        None
    }
}

/// The one package and version a text names as malicious. The text has to say the
/// package is malicious, malware or a backdoor: a write-up of a flaw that names a
/// version is a vulnerability, not a malicious tool, so it gives `None`.
pub fn malicious_package_version(text: &str) -> Option<(String, String)> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("malicious") || lower.contains("malware") || lower.contains("backdoor") {
        named_package_version(text)
    } else {
        None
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
fn is_version(version: &str) -> bool {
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
        }],
        summary: format!(
            "{publisher} names the package {} at version {} as malicious.",
            tool.package, tool.version
        ),
        advisory_ids: Vec::new(),
        defaulted: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record;

    fn day(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    fn sample(kind: &'static str, confidence: char) -> Candidate {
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
    fn a_name_and_version_pair_is_read_when_it_is_the_only_one() {
        assert_eq!(
            named_package_version("New pyxcp@1.2.3 build, see the notes."),
            Some(("pyxcp".into(), "1.2.3".into()))
        );
        assert_eq!(
            named_package_version("Scoped @scope/mcp-tool@2.0.10 is bad"),
            Some(("@scope/mcp-tool".into(), "2.0.10".into()))
        );
        assert_eq!(
            named_package_version("mcp-x@1.0.0 again mcp-x@1.0.0"),
            Some(("mcp-x".into(), "1.0.0".into()))
        );
    }

    #[test]
    fn a_text_without_one_clear_name_and_version_names_no_tool() {
        assert_eq!(named_package_version("no pair here"), None);
        assert_eq!(named_package_version("write to ops@example.com"), None);
        assert_eq!(named_package_version("mcp-a@1.0.0 and mcp-b@2.0.0"), None);
        assert_eq!(named_package_version("mcp-a@1.2"), None);
        assert_eq!(named_package_version("mcp-a@v1.2.3"), None);
        assert_eq!(named_package_version("mcp-a@1..3"), None);
        assert_eq!(named_package_version("@1.2.3"), None);
        assert_eq!(named_package_version("123@1.2.3"), None);
        assert_eq!(named_package_version("mcp a!@1.2.3"), None);
    }

    #[test]
    fn a_pair_counts_as_a_malicious_tool_only_when_the_text_says_so() {
        assert_eq!(
            malicious_package_version("Malicious npm package mcp-evil@1.0.0 steals keys"),
            Some(("mcp-evil".into(), "1.0.0".into()))
        );
        assert_eq!(
            malicious_package_version("Malware found in mcp-evil@1.0.0"),
            Some(("mcp-evil".into(), "1.0.0".into()))
        );
        assert_eq!(
            malicious_package_version("Prompt injection flaw in mcp-proxy@2.1.0"),
            None
        );
        assert_eq!(
            malicious_package_version("Malicious code in mcp-a@1.0.0 and mcp-b@1.0.0"),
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
