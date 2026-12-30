//! The generator. It owns the wording of every public record: the slug, the title, the public
//! line, who found it, and the file itself. A record file is only ever what [`render`] writes,
//! so a change of wording is a change here or in `taxonomy/overrides.toml`, never a hand edit.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use toml::{Table, Value};

use crate::collect::candidate::toml_string;
use crate::date::Date;
use crate::defang;
use crate::evidence::FIRST_PARTY;
use crate::record::{self, Record, SCHEMA_VERSION};

pub const OVERRIDES_PATH: &str = "taxonomy/overrides.toml";
/// The longest slug, date included.
pub const MAX_SLUG: usize = 120;
/// The longest public line.
pub const MAX_PUBLIC_LINE: usize = 400;
/// The kinds of source a record can be found by.
pub const SOURCE_TYPES: [&str; 3] = ["advisory", "own-find", "researcher-report"];
/// The verdicts a record can carry.
pub const VERDICTS: [&str; 6] = [
    "malware",
    "proof-of-concept",
    "protestware",
    "telemetry",
    "vulnerable",
    "withdrawn",
];
pub const REFERENCE_TYPES: [&str; 3] = ["advisory", "fix", "release"];

/// The file extensions that name a model format. An extension shared by several formats,
/// such as `.bin`, is left out, so a format is never guessed.
const FORMATS: [(&str, &str); 24] = [
    ("ckpt", "PyTorch"),
    ("dill", "dill"),
    ("gguf", "GGUF"),
    ("h5", "HDF5"),
    ("hdf5", "HDF5"),
    ("joblib", "joblib"),
    ("keras", "Keras"),
    ("mlmodel", "Core ML"),
    ("msgpack", "MessagePack"),
    ("nemo", "NeMo"),
    ("npy", "NumPy"),
    ("npz", "NumPy"),
    ("onnx", "ONNX"),
    ("pb", "TensorFlow"),
    ("pickle", "pickle"),
    ("pkl", "pickle"),
    ("pt", "PyTorch"),
    ("pt2", "PyTorch"),
    ("pte", "ExecuTorch"),
    ("pth", "PyTorch"),
    ("safetensors", "safetensors"),
    ("skops", "skops"),
    ("tensors", "tensorizer"),
    ("tflite", "TFLite"),
];

/// What a record's source says about how the threat works, where its category is too coarse or
/// wrong: the key, the category it implies, the words for the title and the words after "said to".
const MECHANISMS: [(&str, Option<&str>, &str, &str); 8] = [
    (
        "backdoor",
        Some("MT-GRAPH-BACKDOOR"),
        "backdoor",
        "change its output for a trigger input",
    ),
    (
        "graph-backdoor",
        Some("MT-GRAPH-BACKDOOR"),
        "graph backdoor",
        "change its output through a trigger built into the model graph",
    ),
    (
        "graph-op",
        Some("MT-GRAPH-OP"),
        "graph operation",
        "reach files, processes or Python through graph operations",
    ),
    (
        "loader-code",
        Some("MT-LOADER-CODE"),
        "loader code",
        "run code from the repository when the model is loaded",
    ),
    (
        "metadata-backdoor",
        Some("MT-GRAPH-BACKDOOR"),
        "metadata backdoor",
        "change its output through a combination of metadata fields",
    ),
    (
        "server-input",
        None,
        "server code execution",
        "let an attacker run code on a server that reads its input",
    ),
    (
        "template-exec",
        Some("MT-TEMPLATE-EXEC"),
        "chat template code execution",
        "run code when the chat template is rendered",
    ),
    (
        "weight-backdoor",
        Some("MT-WEIGHT-BACKDOOR"),
        "weight backdoor",
        "change its output through a trigger held in the weights",
    ),
];
/// The key for a claim that neither the source nor a check of ours supports.
const UNCONFIRMED: &str = "unconfirmed";

/// Per record wording that a template cannot produce, from `taxonomy/overrides.toml`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Overrides {
    pub title: BTreeMap<String, String>,
    pub public_line: BTreeMap<String, String>,
    /// Keyed by the id a record had before it got its slug.
    pub slug: BTreeMap<String, String>,
    /// A key of [`MECHANISMS`], or `unconfirmed`.
    pub mechanism: BTreeMap<String, String>,
}

impl Overrides {
    /// Reads the overrides under `root`. A missing file means there are none.
    pub fn load(root: &Path) -> Result<Self, String> {
        let path = root.join(OVERRIDES_PATH);
        match fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("cannot read {}: {e}", path.display())),
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let table: Table = text.parse().map_err(|e| format!("not valid TOML: {e}"))?;
        let mut out = Self::default();
        for (section, value) in table {
            let target = match section.as_str() {
                "title" => &mut out.title,
                "public_line" => &mut out.public_line,
                "slug" => &mut out.slug,
                "mechanism" => &mut out.mechanism,
                other => return Err(format!("'{other}' is not an override section")),
            };
            let Value::Table(entries) = value else {
                return Err(format!("'{section}' must be a table"));
            };
            for (id, text) in entries {
                let Value::String(text) = text else {
                    return Err(format!("the {section} override for {id} must be text"));
                };
                if section == "mechanism"
                    && text != UNCONFIRMED
                    && !MECHANISMS.iter().any(|(key, ..)| *key == text)
                {
                    return Err(format!(
                        "'{text}' is not a mechanism, in the entry for {id}"
                    ));
                }
                target.insert(id, text);
            }
        }
        Ok(out)
    }
}

/// Lower case letters and digits, with single hyphens between the runs.
pub fn slugify(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

fn cut_slug(slug: String) -> String {
    if slug.len() <= MAX_SLUG {
        return slug;
    }
    let head = &slug[..MAX_SLUG];
    let at = head.rfind('-').unwrap_or(MAX_SLUG);
    head[..at].trim_end_matches('-').to_string()
}

fn is_package_hub(hub: &str) -> bool {
    hub == "npm" || hub == "pypi"
}

fn registry_name(hub: &str) -> &str {
    match hub {
        "pypi" => "PyPI",
        "huggingface" => "Hugging Face",
        other => other,
    }
}

/// The readable id of a record: its date and what it is about. A runtime flaw keeps an id a
/// person already chose, and one made from a web address is replaced by product and category.
pub fn slug(r: &Record) -> String {
    let date = r.date.to_string();
    let body = match r.subjects.first() {
        Some(s) if r.kind != "runtime-vulnerability" => {
            let name = slugify(&s.repo);
            if is_package_hub(&s.hub) {
                format!("{name}-malware")
            } else {
                name
            }
        }
        _ => {
            let from_address = [
                "-github-com-",
                "-osv-dev-",
                "-huggingface-co-",
                "-nvd-nist-",
            ]
            .iter()
            .any(|mark| r.id.contains(mark));
            if !from_address && r.id.starts_with(&format!("{date}-")) {
                return r.id.clone();
            }
            let product = r.affected.first().map_or("flaw", |a| a.product.as_str());
            let category = r.categories.first().map_or("", String::as_str);
            format!("{}-{}", slugify(product), slugify(category_noun(category)))
        }
    };
    cut_slug(format!("{date}-{body}"))
}

/// `wanted`, or `wanted` with the first counter that is not in `taken`.
pub fn unique(wanted: &str, taken: &BTreeSet<String>) -> String {
    if !taken.contains(wanted) {
        return wanted.to_string();
    }
    let mut n = 2usize;
    loop {
        let candidate = format!("{wanted}-{n}");
        if !taken.contains(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

fn category_noun(category: &str) -> &'static str {
    match category {
        "MT-EXEC-DESERIALISE" | "MT-EXEC-INDIRECT" | "MT-EXEC-NETWORK" => "code execution",
        "MT-EVASION-MALFORMED" => "malformed file",
        "MT-LAYER-CODE" => "layer code",
        "MT-CUSTOM-OBJECT" => "custom object",
        "MT-GRAPH-OP" => "graph operation",
        "MT-ARCHIVE-TRAVERSAL" => "archive traversal",
        "MT-EMBEDDED-PAYLOAD" => "embedded payload",
        "MT-SUSPICIOUS-STRINGS" => "suspicious strings",
        "MT-RESOURCE-EXHAUSTION" => "resource exhaustion",
        "MT-GRAPH-BACKDOOR" => "backdoor",
        "MT-TEMPLATE-EXEC" => "chat template code execution",
        "MT-TEMPLATE-INJECT" => "chat template injection",
        "MT-LOADER-CODE" => "loader code",
        "MT-RUNNER-MEMORY" => "memory flaw",
        "MT-RUNNER-EXEC" => "runner code execution",
        "MT-WEIGHT-BACKDOOR" => "weight backdoor",
        _ => "threat",
    }
}

/// What the category does, as the words that follow "is said to".
fn category_does(category: &str) -> &'static str {
    match category {
        "MT-EXEC-DESERIALISE" | "MT-EXEC-INDIRECT" => "run code when the file is loaded",
        "MT-EXEC-NETWORK" => "reach the network when the file is loaded",
        "MT-EVASION-MALFORMED" => "be malformed so that some scanners stop early",
        "MT-LAYER-CODE" => "run code held in a model layer when the model is loaded",
        "MT-CUSTOM-OBJECT" => "call code outside the framework through a custom object",
        "MT-GRAPH-OP" => "reach files, processes or Python through graph operations",
        "MT-ARCHIVE-TRAVERSAL" => "write files outside the folder it is unpacked into",
        "MT-EMBEDDED-PAYLOAD" => "hide a program or data inside the file",
        "MT-SUSPICIOUS-STRINGS" => "carry code or commands as text",
        "MT-RESOURCE-EXHAUSTION" => "exhaust memory or disk when loaded",
        "MT-GRAPH-BACKDOOR" => "change its output for a trigger input",
        "MT-TEMPLATE-EXEC" => "run code when the chat template is rendered",
        "MT-TEMPLATE-INJECT" => "add hidden instructions through the chat template",
        "MT-LOADER-CODE" => "run code from the repository when the model is loaded",
        "MT-WEIGHT-BACKDOOR" => "change its answers when a trigger appears in the input",
        "MT-RUNNER-MEMORY" => "crash the software or misuse its memory",
        "MT-RUNNER-EXEC" => "let an attacker run code",
        _ => "harm whoever uses it",
    }
}

/// The model formats among these file names, sorted and without repeats.
pub fn formats<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let found: BTreeSet<&str> = names
        .into_iter()
        .filter_map(|name| name.rsplit_once('.'))
        .filter_map(|(_, ext)| {
            let ext = ext.to_ascii_lowercase();
            FORMATS.iter().find(|(e, _)| *e == ext).map(|(_, f)| *f)
        })
        .collect();
    found.into_iter().map(str::to_string).collect()
}

/// Whether `name` is a format the generator can write.
pub fn known_format(name: &str) -> bool {
    FORMATS.iter().any(|(_, f)| *f == name)
}

fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + chars.as_str()
    })
}

fn subject_name(r: &Record) -> &str {
    r.subjects
        .first()
        .map(|s| s.repo.as_str())
        .or_else(|| r.affected.first().map(|a| a.product.as_str()))
        .unwrap_or("unnamed")
}

/// The flaw part of a runtime record's title, without the product name the title may already hold.
fn flaw(title: &str, product: &str) -> String {
    let mut text = title.trim();
    if let Some((head, rest)) = text.split_once(':') {
        if head.eq_ignore_ascii_case(product) {
            text = rest.trim();
        }
    }
    let tail = format!("({product})");
    text.strip_suffix(&tail).unwrap_or(text).trim().to_string()
}

/// The template title. It says what the thing is, then names it.
fn template_title(r: &Record, words: Words) -> String {
    let category = r.categories.first().map_or("", String::as_str);
    let name = subject_name(r);
    if r.withdrawn {
        return format!("Withdrawn report: {name}");
    }
    if r.kind == "runtime-vulnerability" {
        let product = r.affected.first().map_or(name, |a| a.product.as_str());
        if let (true, Some(s)) = (r.poc, r.subjects.first()) {
            let noun = category_noun(category);
            return format!("{product}: {noun} proof of concept, {}", s.repo)
                .chars()
                .take(200)
                .collect();
        }
        let mut text = flaw(&r.title, product);
        // A product such as llama.cpp keeps its own capitals, so only the flaw is left as written.
        if text.is_empty() {
            text = category_noun(category).to_string();
        }
        return format!("{product}: {text}").chars().take(200).collect();
    }
    let hub = r.subjects.first().map_or("", |s| s.hub.as_str());
    if r.kind == "malicious-skill" {
        let what = if is_package_hub(hub) {
            format!("Malicious {} package", registry_name(hub))
        } else {
            "Malicious agent skill".to_string()
        };
        return format!("{what}: {name}");
    }
    let format = match r.format.as_slice() {
        [one] => format!("{one} "),
        _ => String::new(),
    };
    let what = if r.poc {
        format!("{format}{} proof of concept", words.0)
    } else if category.ends_with("-BACKDOOR") {
        format!("Backdoored {format}model on {}", registry_name(hub))
    } else if category.starts_with("MT-TEMPLATE") {
        format!("Malicious chat template on {}", registry_name(hub))
    } else {
        format!("Malicious {format}model on {}", registry_name(hub))
    };
    let what = capitalise(&what);
    format!("{what}: {name}").chars().take(200).collect()
}

fn status_sentence(r: &Record) -> &'static str {
    let package = r.subjects.first().is_some_and(|s| is_package_hub(&s.hub));
    match (r.status.as_str(), package) {
        ("removed", true) => " The package has since been removed.",
        ("removed", false) => " The repository has since been removed.",
        ("disabled", _) => " The host has since disabled it.",
        _ => "",
    }
}

fn runtime_line(r: &Record) -> String {
    let category = r.categories.first().map_or("", String::as_str);
    let product = r
        .affected
        .first()
        .map_or_else(|| subject_name(r), |a| a.product.as_str());
    let mut line = format!("A flaw in {product} that can {}.", category_does(category));
    if let Some(a) = r.affected.first() {
        if !a.versions.is_empty() && a.versions != "unknown" {
            line.push_str(&format!(" Affected versions: {}.", a.versions));
        }
        if !a.fixed.is_empty() {
            line.push_str(&format!(" Fixed in {}.", a.fixed));
        }
    }
    line
}

fn package_line(r: &Record) -> String {
    let hub = r.subjects.first().map_or("", |s| s.hub.as_str());
    let thing = if is_package_hub(hub) {
        format!("this {} package", registry_name(hub))
    } else {
        "this agent skill".to_string()
    };
    let versions = r.affected.first().map_or("", |a| a.versions.as_str());
    let mut line = match versions {
        "" => format!("{} is reported as malicious.", capitalise(&thing)),
        "all versions" => format!("Every version of {thing} is reported as malicious."),
        many if many.contains(',') => {
            format!("Versions {many} of {thing} are reported as malicious.")
        }
        one => format!("Version {one} of {thing} is reported as malicious."),
    };
    if !r.found_by.is_empty() {
        line.push_str(&format!(" Source: {}.", r.found_by));
    }
    line
}

/// The template public line: the verdict and what the thing does, with no advice.
fn template_line(r: &Record, words: Words) -> String {
    if r.withdrawn {
        let on = r.withdrawn_on.unwrap_or(r.date);
        return format!("Withdrawn on {on}: its source withdrew the report.");
    }
    let category = r.categories.first().map_or("", String::as_str);
    let mut line = match r.kind.as_str() {
        "runtime-vulnerability" => runtime_line(r),
        "malicious-skill" => package_line(r),
        _ if r.unverified => {
            "Published as a proof of concept. What it does is not confirmed.".to_string()
        }
        _ if r.poc => match r.affected.first() {
            Some(a) if category.starts_with("MT-RUNNER") => format!(
                "Proof of concept for a flaw in {}, said to {}.",
                a.product, words.1
            ),
            _ => format!("Proof of concept, said to {}.", words.1),
        },
        _ => {
            let by = if r.found_by.is_empty() {
                String::new()
            } else {
                format!(" by {}", r.found_by)
            };
            format!("Reported as malicious{by}, said to {}.", words.1)
        }
    };
    line.push_str(status_sentence(r));
    if r.disputed {
        line = format!("Disputed. {line}");
    }
    line.chars().take(MAX_PUBLIC_LINE).collect()
}

/// Who reported a record and what kind of source that is. Both are empty when the only source
/// is the subject's own page and it does not present itself as anyone's report.
fn finder(r: &Record) -> (String, String) {
    if r.sources.iter().any(|s| s.publisher == FIRST_PARTY) {
        return (FIRST_PARTY.to_string(), "own-find".to_string());
    }
    let first = r
        .sources
        .iter()
        .filter(|s| s.primary)
        .min_by(|a, b| (a.published, &a.url).cmp(&(b.published, &b.url)))
        .or_else(|| r.sources.first());
    let Some(source) = first else {
        return (String::new(), String::new());
    };
    if source.publisher == "Hugging Face" {
        let owner = r
            .subjects
            .first()
            .and_then(|s| s.repo.split_once('/'))
            .map(|(owner, _)| owner);
        return match owner {
            Some(owner) if r.poc => (owner.to_string(), "researcher-report".to_string()),
            _ => (String::new(), String::new()),
        };
    }
    let advisory = source.publisher.contains("advisor")
        || source.publisher.contains("Advisor")
        || source.publisher.contains("OpenSSF")
        || source.url.contains("/advisories/");
    let kind = if advisory {
        "advisory"
    } else {
        "researcher-report"
    };
    (source.publisher.clone(), kind.to_string())
}

fn verdict(r: &Record) -> &'static str {
    if r.withdrawn {
        "withdrawn"
    } else if r.kind == "runtime-vulnerability" {
        "vulnerable"
    } else if r.poc {
        "proof-of-concept"
    } else {
        "malware"
    }
}

/// Who is exposed, in the words the record's own fields support.
fn affected_who(r: &Record) -> String {
    // A claim nobody confirmed exposes nobody we can name.
    if r.withdrawn || (r.unverified && r.kind == "malicious-model") {
        return String::new();
    }
    if r.kind == "runtime-vulnerability" {
        return r
            .affected
            .first()
            .map_or_else(String::new, |a| match a.versions.as_str() {
                "" | "unknown" => format!("Users of {}.", a.product),
                versions => match versions.strip_prefix("< ") {
                    Some(first) => format!("Users of {}, versions before {first}.", a.product),
                    None => format!("Users of {}, versions {versions}.", a.product),
                },
            });
    }
    let Some(subject) = r.subjects.first() else {
        return String::new();
    };
    let name = &subject.repo;
    if is_package_hub(&subject.hub) {
        let registry = registry_name(&subject.hub);
        let versions = r.affected.first().map_or("", |a| a.versions.as_str());
        return match versions {
            "" => format!("Anyone who installed the {registry} package {name}."),
            "all versions" => {
                format!("Anyone who installed any version of the {registry} package {name}.")
            }
            some => format!("Anyone who installed {name} {some} from {registry}."),
        };
    }
    if r.kind == "malicious-skill" {
        return format!("Anyone who installed the agent skill {name}.");
    }
    format!("Anyone who loads or runs files from {name}.")
}

fn fixed_by(r: &Record) -> String {
    r.affected
        .iter()
        .find(|a| !a.fixed.is_empty())
        .map_or_else(String::new, |a| format!("fixed in {}", a.fixed))
}

/// The sources that are advisories, as references.
pub fn advisory_references(sources: &[record::Source]) -> Vec<record::Reference> {
    sources
        .iter()
        .filter(|s| s.url.contains("/advisories/") || s.url.starts_with("https://osv.dev/"))
        .map(|s| record::Reference {
            kind: "advisory".to_string(),
            url: s.url.clone(),
        })
        .collect()
}

/// The noun for the title and the words for the line.
type Words = (&'static str, &'static str);

/// Applies the record's mechanism, if it has one, and returns the words for its templates.
fn words(r: &mut Record, overrides: &Overrides) -> Words {
    let key = overrides.mechanism.get(&r.id).map_or("", String::as_str);
    if key == UNCONFIRMED {
        r.unverified = true;
    }
    let found = MECHANISMS.iter().find(|(name, ..)| *name == key);
    if let Some((_, Some(category), _, _)) = found {
        r.categories = vec![(*category).to_string()];
    }
    let category = r.categories.first().map_or("", String::as_str);
    found.map_or_else(
        || (category_noun(category), category_does(category)),
        |(_, _, noun, does)| (*noun, *does),
    )
}

/// Whether our scanner saw the subject before anyone else published it. The other sources give
/// a day only, so it must be an earlier day.
fn early_find(r: &Record) -> bool {
    let Some(seen) = &r.first_seen else {
        return false;
    };
    let public = r
        .sources
        .iter()
        .filter(|s| s.publisher != FIRST_PARTY)
        .map(|s| s.published)
        .min();
    r.found_by == FIRST_PARTY && public.is_some_and(|day| seen.day < day)
}

/// Writes every derived field of a record from its other fields and the overrides.
pub fn apply(r: &mut Record, overrides: &Overrides) {
    r.schema_version = SCHEMA_VERSION;
    let words = words(r, overrides);
    let (found_by, source_type) = finder(r);
    r.found_by = found_by;
    r.source_type = source_type;
    r.early_find = early_find(r);
    r.verdict = verdict(r).to_string();
    r.finding_count = u32::try_from(r.categories.len()).unwrap_or(u32::MAX);
    r.affected_who = affected_who(r);
    r.fixed_by = fixed_by(r);
    r.model_name = match r.subjects.first() {
        Some(s) if r.kind == "malicious-model" => {
            s.repo.rsplit('/').next().unwrap_or_default().to_string()
        }
        _ => String::new(),
    };
    r.title = overrides
        .title
        .get(&r.id)
        .filter(|_| !r.withdrawn)
        .cloned()
        .unwrap_or_else(|| template_title(r, words));
    // A hand written line still states where the subject stands now.
    r.public_line = match overrides.public_line.get(&r.id) {
        Some(line) if !r.withdrawn => format!("{line}{}", status_sentence(r)),
        Some(line) if line.starts_with("Withdrawn") => line.clone(),
        _ => template_line(r, words),
    };
}

fn list(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|i| toml_string(i)).collect();
    format!("[{}]", quoted.join(", "))
}

fn text_line(out: &mut String, key: &str, value: &str) {
    out.push_str(&format!("{key} = {}\n", toml_string(value)));
}

fn date_line(out: &mut String, key: &str, value: Option<Date>) {
    if let Some(value) = value {
        out.push_str(&format!("{key} = {value}\n"));
    }
}

fn stamp_line(out: &mut String, key: &str, value: Option<&record::FirstSeen>) {
    if let Some(value) = value {
        out.push_str(&format!("{key} = {}\n", value.text));
    }
}

fn header(r: &Record) -> String {
    let mut out = format!("schema_version = {}\n", r.schema_version);
    text_line(&mut out, "id", &r.id);
    if !r.aliases.is_empty() {
        out.push_str(&format!("aliases = {}\n", list(&r.aliases)));
    }
    text_line(&mut out, "kind", &r.kind);
    text_line(&mut out, "title", &r.title);
    text_line(&mut out, "public_line", &r.public_line);
    date_line(&mut out, "date", Some(r.date));
    text_line(&mut out, "date_precision", &r.date_precision);
    date_line(&mut out, "disclosed", Some(r.disclosed));
    date_line(&mut out, "added", r.added);
    stamp_line(&mut out, "detected_at", r.detected_at.as_ref());
    stamp_line(&mut out, "modified_at", r.modified_at.as_ref());
    out.push_str(&format!("category = {}\n", list(&r.categories)));
    text_line(&mut out, "layer", &r.layer);
    text_line(&mut out, "severity", &r.severity);
    text_line(&mut out, "confidence", &r.confidence);
    text_line(&mut out, "real_harm", &r.real_harm);
    out.push_str(&format!("poc = {}\n", r.poc));
    if r.unverified {
        out.push_str("unverified = true\n");
    }
    text_line(&mut out, "status", &r.status);
    date_line(&mut out, "status_checked", Some(r.status_checked));
    date_line(&mut out, "removed", r.removed);
    out.push_str(&format!("disputed = {}\n", r.disputed));
    if r.withdrawn {
        out.push_str("withdrawn = true\n");
    }
    date_line(&mut out, "withdrawn_on", r.withdrawn_on);
    stamp_line(&mut out, "first_seen", r.first_seen.as_ref());
    text_line(&mut out, "found_by", &r.found_by);
    text_line(&mut out, "source_type", &r.source_type);
    if r.early_find {
        out.push_str("early_find = true\n");
    }
    text_line(&mut out, "model_name", &r.model_name);
    out.push_str(&format!("format = {}\n", list(&r.format)));
    text_line(&mut out, "verdict", &r.verdict);
    out.push_str(&format!("finding_count = {}\n", r.finding_count));
    text_line(&mut out, "affected_who", &r.affected_who);
    text_line(&mut out, "fixed_by", &r.fixed_by);
    text_line(&mut out, "score", &r.score);
    out.push_str(&format!("cwe = {}\n", list(&r.cwe)));
    out
}

fn tables(r: &Record) -> String {
    let mut out = String::new();
    for s in &r.subjects {
        out.push_str("\n[[subjects]]\n");
        text_line(&mut out, "hub", &s.hub);
        text_line(&mut out, "repo", &s.repo);
        if !s.revision.is_empty() {
            text_line(&mut out, "revision", &s.revision);
        }
    }
    for a in &r.affected {
        out.push_str("\n[[affected]]\n");
        text_line(&mut out, "product", &a.product);
        text_line(&mut out, "versions", &a.versions);
        text_line(&mut out, "fixed", &a.fixed);
        out.push_str(&format!("ids = {}\n", list(&a.ids)));
    }
    for s in &r.sources {
        out.push_str("\n[[sources]]\n");
        text_line(&mut out, "url", &defang::written(r, &s.url));
        text_line(&mut out, "publisher", &s.publisher);
        date_line(&mut out, "published", Some(s.published));
        out.push_str(&format!("primary = {}\n", s.primary));
        if let Some(analyst) = &s.analyst {
            text_line(&mut out, "analyst", analyst);
        }
    }
    for reference in &r.references {
        out.push_str("\n[[references]]\n");
        text_line(&mut out, "type", &reference.kind);
        text_line(&mut out, "url", &defang::written(r, &reference.url));
    }
    if let Some(found) = &r.indicators {
        let n = &found.network;
        out.push_str("\n[indicators.network]\n");
        for (key, values) in [("ip", &n.ip), ("domain", &n.domain), ("url", &n.url)] {
            if !values.is_empty() {
                out.push_str(&format!("{key} = {}\n", list(values)));
            }
        }
        if !n.port.is_empty() {
            let ports: Vec<String> = n.port.iter().map(ToString::to_string).collect();
            out.push_str(&format!("port = [{}]\n", ports.join(", ")));
        }
    }
    out
}

/// The whole public record file.
pub fn render(r: &Record) -> String {
    let mut out = format!("+++\n{}{}+++\n\n## Sources\n\n", header(r), tables(r));
    for s in &r.sources {
        // Inline code keeps GitHub from turning a defanged address into a link.
        let link = if defang::dangerous(r, &s.url) {
            format!("`{}`", defang::defang(&s.url))
        } else {
            s.url.clone()
        };
        out.push_str(&format!("- {}, {}: {link}\n", s.publisher, s.published));
    }
    out
}

/// The record text as the generator writes it today.
pub fn canonical(text: &str, overrides: &Overrides) -> Result<String, String> {
    let mut r = record::parse(text)?;
    apply(&mut r, overrides);
    Ok(render(&r))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::record::tests::GOOD;

    pub(crate) fn sample() -> Record {
        let mut r = record::parse(GOOD).unwrap();
        r.subjects[0].files.clear();
        apply(&mut r, &Overrides::default());
        r
    }

    fn redo(mut r: Record) -> Record {
        apply(&mut r, &Overrides::default());
        r
    }

    #[test]
    fn a_rendered_record_reads_back_the_same_and_renders_to_the_same_bytes() {
        let mut r = sample();
        r.aliases = vec!["2026-11-27-old".into()];
        r.added = Some(r.date);
        r.detected_at = Some(record::FirstSeen {
            day: r.date,
            text: "2026-11-27T02:00:00Z".into(),
        });
        r.modified_at = r.detected_at.clone();
        r.verdict = "malware".into();
        r.finding_count = 2;
        r.affected_who = "Users.".into();
        r.fixed_by = "fixed in 1".into();
        r.score = "7.8".into();
        r.cwe = vec!["CWE-190".into()];
        r.references = vec![record::Reference {
            kind: "fix".into(),
            url: "https://example.org/c".into(),
        }];
        r.removed = Some(r.date);
        r.unverified = true;
        r.withdrawn = true;
        r.withdrawn_on = Some(r.date);
        r.first_seen = Some(record::FirstSeen {
            day: r.date,
            text: "2026-11-27T01:00:00Z".into(),
        });
        r.format = vec!["GGUF".into()];
        r.subjects[0].revision = "abc".into();
        r.sources[0].analyst = Some("A. Person".into());
        r.indicators = Some(crate::indicators::Indicators {
            network: crate::indicators::Network {
                ip: vec!["203.0.113[.]7".into()],
                domain: vec!["evil[.]example".into()],
                url: vec!["hxxps://evil[.]example/a".into()],
                port: vec![443],
            },
        });
        let text = render(&r);
        let back = record::parse(&text).unwrap();
        assert_eq!(render(&back), text);
        assert_eq!(back.aliases, r.aliases);
        assert_eq!(back.format, r.format);
        assert_eq!(back.removed, r.removed);
        assert!(back.unverified);
    }

    #[test]
    fn canonical_is_idempotent_and_refuses_a_file_that_does_not_parse() {
        let once = canonical(&render(&sample()), &Overrides::default()).unwrap();
        assert_eq!(canonical(&once, &Overrides::default()).unwrap(), once);
        assert!(canonical("nothing", &Overrides::default()).is_err());
    }

    #[test]
    fn titles_lead_with_what_the_thing_is() {
        let mut r = sample();
        assert_eq!(r.title, "Code execution proof of concept: owner/name");
        r.format = vec!["safetensors".into()];
        assert_eq!(
            redo(r.clone()).title,
            "Safetensors code execution proof of concept: owner/name"
        );
        r.format.clear();
        r.poc = false;
        assert_eq!(
            redo(r.clone()).title,
            "Malicious model on Hugging Face: owner/name"
        );
        r.categories = vec!["MT-WEIGHT-BACKDOOR".into()];
        assert!(redo(r.clone()).title.starts_with("Backdoored model on"));
        r.categories = vec!["MT-TEMPLATE-INJECT".into()];
        assert!(redo(r.clone()).title.starts_with("Malicious chat template"));
        r.kind = "malicious-skill".into();
        r.subjects[0].hub = "npm".into();
        r.subjects[0].repo = "bitget-wallet-skill".into();
        assert_eq!(
            redo(r.clone()).title,
            "Malicious npm package: bitget-wallet-skill"
        );
        r.subjects[0].hub = "clawhub".into();
        assert!(redo(r.clone()).title.starts_with("Malicious agent skill"));
        r.withdrawn = true;
        assert!(redo(r).title.starts_with("Withdrawn report: "));
    }

    #[test]
    fn a_runtime_title_is_the_product_and_the_flaw_once() {
        let mut r = sample();
        r.kind = "runtime-vulnerability".into();
        r.categories = vec!["MT-RUNNER-MEMORY".into()];
        r.affected[0].product = "llama.cpp".into();
        assert_eq!(
            redo(r.clone()).title,
            "llama.cpp: memory flaw proof of concept, owner/name"
        );
        r.poc = false;
        for given in [
            "Heap overflow (llama.cpp)",
            "llama.cpp: Heap overflow",
            "Heap overflow",
        ] {
            r.title = given.into();
            let once = redo(r.clone());
            assert_eq!(once.title, "llama.cpp: Heap overflow", "{given}");
            assert_eq!(redo(once.clone()).title, once.title);
        }
        r.title = String::new();
        assert_eq!(redo(r.clone()).title, "llama.cpp: memory flaw");
        assert!(redo(r.clone()).public_line.contains("Fixed in 1.0."));
        r.kind = "malicious-model".into();
        r.categories = vec!["MT-RUNNER-EXEC".into()];
        r.poc = true;
        assert!(redo(r)
            .public_line
            .starts_with("Proof of concept for a flaw in llama.cpp"));
    }

    #[test]
    fn the_public_line_states_the_verdict_and_gives_no_advice() {
        let mut r = sample();
        assert_eq!(
            r.public_line,
            "Proof of concept, said to run code when the file is loaded."
        );
        r.unverified = true;
        assert!(redo(r.clone()).public_line.contains("not confirmed"));
        r.unverified = false;
        r.poc = false;
        r.sources[0].publisher = "JFrog".into();
        r.status = "removed".into();
        r.disputed = true;
        let line = redo(r.clone()).public_line;
        assert!(line.starts_with("Disputed. Reported as malicious by JFrog, said to"));
        assert!(line.ends_with("The repository has since been removed."));
        r.sources.clear();
        r.status = "disabled".into();
        r.disputed = false;
        let line = redo(r.clone()).public_line;
        assert!(line.starts_with("Reported as malicious, said"), "{line}");
        assert!(line.contains("disabled it"));
        r.kind = "malicious-skill".into();
        r.subjects[0].hub = "pypi".into();
        r.status = "removed".into();
        r.affected[0].versions = "all versions".into();
        assert_eq!(
            redo(r.clone()).public_line,
            "Every version of this PyPI package is reported as malicious. The package has since been removed."
        );
        r.affected[0].versions = "2.0".into();
        r.status = "live".into();
        assert!(redo(r.clone())
            .public_line
            .starts_with("Version 2.0 of this PyPI"));
        r.affected[0].versions = "2.0, 2.1".into();
        assert!(redo(r.clone())
            .public_line
            .starts_with("Versions 2.0, 2.1 of"));
        r.affected.clear();
        r.subjects[0].hub = "clawhub".into();
        assert_eq!(
            redo(r.clone()).public_line,
            "This agent skill is reported as malicious."
        );
        r.withdrawn = true;
        assert!(redo(r).public_line.starts_with("Withdrawn on 2026-11-27"));
    }

    #[test]
    fn who_found_it_follows_the_source() {
        let mut r = sample();
        let found = |r: &Record| (r.found_by.clone(), r.source_type.clone());
        assert_eq!(
            found(&r),
            ("Example Labs".into(), "researcher-report".into())
        );
        r.sources[0].publisher = "GitHub Advisory Database".into();
        assert_eq!(found(&redo(r.clone())).1, "advisory");
        r.sources[0].publisher = "Hugging Face".into();
        r.sources[0].primary = false;
        assert_eq!(found(&redo(r.clone())).0, "owner");
        r.poc = false;
        assert_eq!(found(&redo(r.clone())), (String::new(), String::new()));
        r.sources[0].publisher = FIRST_PARTY.into();
        assert_eq!(found(&redo(r.clone())).1, "own-find");
    }

    #[test]
    fn verdict_fix_and_who_is_affected_come_from_the_fields() {
        let mut r = sample();
        assert_eq!(
            (r.verdict.as_str(), r.finding_count),
            ("proof-of-concept", 1)
        );
        assert_eq!(
            r.affected_who,
            "Anyone who loads or runs files from owner/name."
        );
        assert_eq!(r.fixed_by, "fixed in 1.0");
        r.unverified = true;
        assert_eq!(redo(r.clone()).affected_who, "");
        r.unverified = false;
        r.poc = false;
        assert_eq!(redo(r.clone()).verdict, "malware");
        r.kind = "malicious-skill".into();
        r.subjects[0].hub = "npm".into();
        for (versions, part) in [
            ("", "installed the npm package"),
            ("all versions", "any version of"),
            ("2.0", "owner/name 2.0 from npm"),
        ] {
            r.affected[0].versions = versions.into();
            assert!(redo(r.clone()).affected_who.contains(part), "{versions}");
        }
        r.subjects[0].hub = "clawhub".into();
        assert!(redo(r.clone()).affected_who.contains("agent skill"));
        r.subjects.clear();
        assert_eq!(redo(r.clone()).affected_who, "");
        r.kind = "runtime-vulnerability".into();
        r.affected[0].fixed.clear();
        r.affected[0].versions = "unknown".into();
        let done = redo(r.clone());
        assert_eq!(
            (done.verdict.as_str(), done.fixed_by.as_str()),
            ("vulnerable", "")
        );
        assert_eq!(done.affected_who, "Users of Example runner.");
        r.affected[0].versions = "1.0".into();
        assert!(redo(r.clone()).affected_who.ends_with("versions 1.0."));
        r.affected[0].versions = "< 2".into();
        assert!(redo(r.clone()).affected_who.ends_with("versions before 2."));
        r.affected.clear();
        assert_eq!(redo(r.clone()).affected_who, "");
        r.withdrawn = true;
        let done = redo(r);
        assert_eq!(
            (done.verdict.as_str(), done.affected_who.as_str()),
            ("withdrawn", "")
        );
        let mut sources = sample().sources;
        assert!(advisory_references(&sources).is_empty());
        sources[0].url = "https://osv.dev/vulnerability/MAL-1".into();
        assert_eq!(advisory_references(&sources)[0].kind, "advisory");
    }

    #[test]
    fn a_mechanism_sets_the_category_and_the_words() {
        let text = "[mechanism]\n2026-11-27-example = \"metadata-backdoor\"\n";
        let mut r = sample();
        apply(&mut r, &Overrides::parse(text).unwrap());
        assert_eq!(r.categories, ["MT-GRAPH-BACKDOOR"]);
        assert_eq!(r.title, "Metadata backdoor proof of concept: owner/name");
        assert_eq!(
            r.public_line,
            "Proof of concept, said to change its output through a combination of metadata fields."
        );
        let mut r = sample();
        apply(
            &mut r,
            &Overrides::parse(&text.replace("metadata-backdoor", "server-input")).unwrap(),
        );
        assert_eq!(r.categories, ["MT-EXEC-DESERIALISE"]);
        assert!(r.public_line.contains("on a server"));
        apply(
            &mut r,
            &Overrides::parse(&text.replace("metadata-backdoor", "unconfirmed")).unwrap(),
        );
        assert!(r.unverified && r.public_line.contains("not confirmed"));
        let bad = text.replace("metadata-backdoor", "magic");
        assert!(Overrides::parse(&bad)
            .unwrap_err()
            .contains("not a mechanism"));
        for (key, category, ..) in MECHANISMS {
            let taxonomy = include_str!("../taxonomy/categories.toml");
            let listed = category.is_none_or(|c| taxonomy.contains(&format!("id = \"{c}\"")));
            assert!(listed, "{key}");
        }
    }

    #[test]
    fn an_early_find_is_ours_and_a_day_ahead_of_everyone_else() {
        let mut r = sample();
        r.first_seen = Some(record::FirstSeen {
            day: Date::parse("2026-11-20").unwrap(),
            text: "2026-11-20T00:00:00Z".into(),
        });
        assert!(!redo(r.clone()).early_find);
        let mut ours = r.sources[0].clone();
        ours.publisher = FIRST_PARTY.into();
        r.sources.push(ours);
        let done = redo(r.clone());
        assert!(done.early_find);
        assert!(render(&done).contains("early_find = true"));
        r.first_seen = Some(record::FirstSeen {
            day: r.date,
            text: "2026-11-27T00:00:00Z".into(),
        });
        assert!(!redo(r.clone()).early_find);
        r.first_seen = None;
        assert!(!redo(r).early_find);
    }

    #[test]
    fn overrides_win_over_the_templates() {
        let text = "[title]\n2026-11-27-example = \"T\"\n[public_line]\n2026-11-27-example = \"L\"\n[slug]\nold = \"new\"\n";
        let o = Overrides::parse(text).unwrap();
        let mut r = sample();
        apply(&mut r, &o);
        assert_eq!((r.title.as_str(), r.public_line.as_str()), ("T", "L"));
        r.status = "removed".into();
        apply(&mut r, &o);
        assert_eq!(r.public_line, "L The repository has since been removed.");
        r.withdrawn = true;
        r.withdrawn_on = Some(r.date);
        apply(&mut r, &o);
        assert!(r.title.starts_with("Withdrawn report"));
        assert!(r.public_line.starts_with("Withdrawn on"));
        let said =
            Overrides::parse("[public_line]\n2026-11-27-example = \"Withdrawn: x.\"").unwrap();
        apply(&mut r, &said);
        assert_eq!(r.public_line, "Withdrawn: x.");
        assert_eq!(o.slug["old"], "new");
    }

    #[test]
    fn a_bad_overrides_file_is_refused_with_a_reason() {
        for (text, part) in [
            ("= 1", "not valid"),
            ("[other]\na = \"b\"", "not an override section"),
            ("title = 3", "must be a table"),
            ("[title]\na = 3", "must be text"),
        ] {
            assert!(Overrides::parse(text).unwrap_err().contains(part), "{text}");
        }
    }

    #[test]
    fn overrides_load_from_the_archive_or_are_empty() {
        let dir = std::env::temp_dir().join(format!("mti-ov-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("taxonomy")).unwrap();
        assert_eq!(Overrides::load(&dir).unwrap(), Overrides::default());
        fs::write(dir.join(OVERRIDES_PATH), "[slug]\na = \"b\"\n").unwrap();
        assert_eq!(Overrides::load(&dir).unwrap().slug["a"], "b");
        fs::write(dir.join(OVERRIDES_PATH), "= 1").unwrap();
        assert!(Overrides::load(&dir)
            .unwrap_err()
            .contains("overrides.toml"));
        fs::remove_file(dir.join(OVERRIDES_PATH)).unwrap();
        fs::create_dir(dir.join(OVERRIDES_PATH)).unwrap();
        assert!(Overrides::load(&dir).unwrap_err().contains("cannot read"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn slugs_are_readable() {
        let mut r = sample();
        assert_eq!(slug(&r), "2026-11-27-owner-name");
        r.subjects[0].hub = "npm".into();
        r.subjects[0].repo = "@scope/Pkg_1".into();
        assert_eq!(slug(&r), "2026-11-27-scope-pkg-1-malware");
        r.subjects[0].repo = "a-".repeat(100);
        assert!(slug(&r).len() <= MAX_SLUG && !slug(&r).ends_with('-'));
        r.kind = "runtime-vulnerability".into();
        r.id = "2026-11-27-llama-cpp-overflow".into();
        assert_eq!(slug(&r), r.id);
        r.id = "2026-11-27-github-com-advisories-ghsa-x".into();
        r.categories = vec!["MT-RUNNER-MEMORY".into()];
        assert_eq!(slug(&r), "2026-11-27-example-runner-memory-flaw");
        r.affected.clear();
        r.categories.clear();
        assert_eq!(slug(&r), "2026-11-27-flaw-threat");
    }

    #[test]
    fn a_taken_slug_gets_a_counter() {
        let mut taken = BTreeSet::new();
        assert_eq!(unique("a", &taken), "a");
        taken.insert("a".to_string());
        assert_eq!(unique("a", &taken), "a-2");
        taken.insert("a-2".to_string());
        assert_eq!(unique("a", &taken), "a-3");
    }

    #[test]
    fn formats_come_only_from_extensions_that_name_one() {
        assert_eq!(
            formats(["a.PKL", "b.pickle", "c.bin", "d.gguf", "README"]),
            ["GGUF", "pickle"]
        );
        assert!(known_format("GGUF") && !known_format("bin"));
    }

    #[test]
    fn every_category_in_the_taxonomy_has_its_own_words() {
        let text = include_str!("../taxonomy/categories.toml");
        for line in text.lines() {
            let Some(id) = line.strip_prefix("id = \"") else {
                continue;
            };
            let id = id.trim_end_matches('"');
            if id.starts_with("MT-SUPPLY") || id.starts_with("MT-SKILL") || id.starts_with("MT-MCP")
            {
                continue;
            }
            if id == "MT-TOOL-MALICIOUS" || id == "MT-RUNNER-UPDATE" || id == "MT-RUNNER-EXPOSURE" {
                continue;
            }
            assert_ne!(category_noun(id), "threat", "{id}");
            assert_ne!(category_does(id), "harm whoever uses it", "{id}");
        }
        assert_eq!(category_noun("x"), "threat");
        assert_eq!(category_does("x"), "harm whoever uses it");
        assert_eq!(capitalise(""), "");
    }
}
