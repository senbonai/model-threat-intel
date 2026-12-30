//! One record: a Markdown file with a TOML header between `+++` lines.
//!
//! This module reads the structure only. The rules (enums, dates, sources,
//! categories, the content guard) live in `validate`.

use toml::{Table, Value};

use crate::date::Date;
use crate::defang;
use crate::evidence::{self, Evidence};
use crate::fields;
use crate::indicators::{self, Indicators};

/// The newest record schema. A record without `schema_version` is version 1,
/// which is what every record written before the indicators block uses.
pub const SCHEMA_VERSION: u32 = 5;

/// The severity every withdrawn record carries: the lowest one.
pub const WITHDRAWN_SEVERITY: &str = "low";

/// How the summary of every withdrawn record opens, after any warning line. The reason
/// follows it, so the summary says both that the record is withdrawn and why.
pub const WITHDRAWN_OPENING: &str = "This record is withdrawn because ";

/// A file a subject is known by. Its hash is not published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubjectFile {
    pub name: String,
}

/// A hub repository (kinds A and C).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    pub hub: String,
    pub repo: String,
    pub revision: String,
    pub files: Vec<SubjectFile>,
}

/// A product and its affected versions (kinds B and C).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Affected {
    pub product: String,
    pub versions: String,
    pub fixed: String,
    pub ids: Vec<String>,
}

/// A link by what it offers: `fix`, `release` or `advisory`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub kind: String,
    pub url: String,
}

/// A public source that backs a claim in the record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub url: String,
    pub publisher: String,
    pub published: Date,
    pub primary: bool,
    /// The analyst who did the hand analysis behind this source. Only a first
    /// party source may carry one, and only with a ticket in its evidence.
    pub analyst: Option<String>,
}

/// When one of our scanners first saw a subject: a UTC time to the second.
/// `text` is the value as written, and `day` is its calendar day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstSeen {
    pub day: Date,
    pub text: String,
}

/// A parsed record. Its header fields are checked by `validate`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub id: String,
    pub schema_version: u32,
    pub kind: String,
    pub title: String,
    pub date: Date,
    pub date_precision: String,
    pub disclosed: Date,
    /// The day the record joined the archive. See [`Record::added_on`].
    pub added: Option<Date>,
    pub categories: Vec<String>,
    pub layer: String,
    pub severity: String,
    pub confidence: String,
    pub real_harm: String,
    pub poc: bool,
    pub status: String,
    pub status_checked: Date,
    pub disputed: bool,
    pub first_seen: Option<FirstSeen>,
    pub subjects: Vec<Subject>,
    pub affected: Vec<Affected>,
    pub sources: Vec<Source>,
    pub indicators: Option<Indicators>,
    pub evidence: Option<Evidence>,
    pub withdrawn: bool,
    pub withdrawn_on: Option<Date>,
    /// Ids this record had before, so old links can be followed.
    pub aliases: Vec<String>,
    /// When the archive first recorded the threat, which need not be when a scanner of ours
    /// first saw the subject (that is `first_seen`).
    pub detected_at: Option<FirstSeen>,
    /// When the public record last changed.
    pub modified_at: Option<FirstSeen>,
    pub verdict: String,
    /// How many threat categories the record reports.
    pub finding_count: u32,
    pub affected_who: String,
    pub fixed_by: String,
    /// The CVSS score the advisory gives, as written.
    pub score: String,
    pub cwe: Vec<String>,
    pub references: Vec<Reference>,
    /// The one line a visitor reads.
    pub public_line: String,
    pub found_by: String,
    pub source_type: String,
    pub model_name: String,
    pub format: Vec<String>,
    /// The day a check first found the subject taken down.
    pub removed: Option<Date>,
    /// The claim was never confirmed from its source.
    pub unverified: bool,
    /// Our scanner saw it before anyone else published it.
    pub early_find: bool,
    /// Every detail of the record is free to everyone, signed in or not.
    pub free_in_full: bool,
    pub body: String,
}

impl Record {
    /// The day the record joined the archive, or its disclosure day when it does not say.
    pub fn added_on(&self) -> Date {
        self.added.unwrap_or(self.disclosed)
    }

    /// The text under `## Summary`, joined onto one line.
    pub fn summary(&self) -> String {
        section(&self.body, "## Summary")
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Parses one record file. Errors name the first thing that is wrong.
pub fn parse(text: &str) -> Result<Record, String> {
    let rest = text
        .strip_prefix("+++\n")
        .ok_or("the file must start with a +++ line")?;
    let (header, body) = match rest.find("\n+++\n") {
        Some(end) => (&rest[..end + 1], &rest[end + 5..]),
        None => return Err("the TOML header is not closed by a +++ line".into()),
    };
    let table: Table = header
        .parse()
        .map_err(|e| format!("the TOML header is not valid: {e}"))?;
    if schema_version(&table)? == SCHEMA_VERSION {
        refuse_unknown(&table)?;
    }
    let subjects = fields::tables(&table, "subjects")?
        .into_iter()
        .map(subject)
        .collect::<Result<Vec<_>, _>>()?;
    let affected = fields::tables(&table, "affected")?
        .into_iter()
        .map(affected)
        .collect::<Result<Vec<_>, _>>()?;
    let sources = fields::tables(&table, "sources")?
        .into_iter()
        .map(source)
        .collect::<Result<Vec<_>, _>>()?;
    let indicators = match table.get("indicators") {
        None => None,
        Some(Value::Table(inner)) => Some(indicators::parse(inner)?),
        Some(_) => return Err("'indicators' must be a table".into()),
    };
    let evidence = match table.get("evidence") {
        None => None,
        Some(Value::Table(inner)) => Some(evidence::parse(inner)?),
        Some(_) => return Err("'evidence' must be a table".into()),
    };
    let withdrawn_on = if table.contains_key("withdrawn_on") {
        Some(fields::date(&table, "withdrawn_on")?)
    } else {
        None
    };
    let added = if table.contains_key("added") {
        Some(fields::date(&table, "added")?)
    } else {
        None
    };
    Ok(Record {
        id: fields::string(&table, "id")?,
        schema_version: schema_version(&table)?,
        kind: fields::string(&table, "kind")?,
        title: fields::string(&table, "title")?,
        date: fields::date(&table, "date")?,
        date_precision: fields::string(&table, "date_precision")?,
        disclosed: fields::date(&table, "disclosed")?,
        added,
        categories: fields::strings(&table, "category")?,
        layer: fields::string(&table, "layer")?,
        severity: fields::string(&table, "severity")?,
        confidence: fields::string(&table, "confidence")?,
        real_harm: fields::string(&table, "real_harm")?,
        poc: fields::boolean(&table, "poc")?,
        status: fields::string(&table, "status")?,
        status_checked: fields::date(&table, "status_checked")?,
        disputed: fields::boolean(&table, "disputed")?,
        first_seen: stamp(&table, "first_seen")?,
        subjects,
        affected,
        sources,
        indicators,
        evidence,
        withdrawn: optional_boolean(&table, "withdrawn")?,
        withdrawn_on,
        aliases: fields::strings(&table, "aliases")?,
        detected_at: stamp(&table, "detected_at")?,
        modified_at: stamp(&table, "modified_at")?,
        verdict: fields::optional_string(&table, "verdict")?,
        finding_count: count(&table, "finding_count")?,
        affected_who: fields::optional_string(&table, "affected_who")?,
        fixed_by: fields::optional_string(&table, "fixed_by")?,
        score: fields::optional_string(&table, "score")?,
        cwe: fields::strings(&table, "cwe")?,
        references: fields::tables(&table, "references")?
            .into_iter()
            .map(reference)
            .collect::<Result<Vec<_>, _>>()?,
        public_line: fields::optional_string(&table, "public_line")?,
        found_by: fields::optional_string(&table, "found_by")?,
        source_type: fields::optional_string(&table, "source_type")?,
        model_name: fields::optional_string(&table, "model_name")?,
        format: fields::strings(&table, "format")?,
        removed: match table.get("removed") {
            Some(_) => Some(fields::date(&table, "removed")?),
            None => None,
        },
        unverified: optional_boolean(&table, "unverified")?,
        early_find: optional_boolean(&table, "early_find")?,
        free_in_full: optional_boolean(&table, "free_in_full")?,
        body: body.to_string(),
    })
}

/// Every field schema 5 declares, by table. A field that is not listed here is refused, so
/// adding one is a decision made in this list.
const DECLARED: [(&str, &[&str]); 5] = [
    (
        "",
        &[
            "schema_version",
            "id",
            "aliases",
            "kind",
            "title",
            "public_line",
            "date",
            "date_precision",
            "disclosed",
            "added",
            "detected_at",
            "modified_at",
            "category",
            "layer",
            "severity",
            "confidence",
            "real_harm",
            "poc",
            "unverified",
            "free_in_full",
            "status",
            "status_checked",
            "removed",
            "disputed",
            "withdrawn",
            "withdrawn_on",
            "first_seen",
            "found_by",
            "source_type",
            "model_name",
            "format",
            "verdict",
            "finding_count",
            "affected_who",
            "fixed_by",
            "score",
            "cwe",
            "references",
            "subjects",
            "affected",
            "sources",
            "indicators",
        ],
    ),
    ("subjects", &["hub", "repo", "revision"]),
    ("affected", &["product", "versions", "fixed", "ids"]),
    (
        "sources",
        &["url", "publisher", "published", "primary", "analyst"],
    ),
    ("references", &["type", "url"]),
];

fn refuse_unknown(table: &Table) -> Result<(), String> {
    for (name, declared) in DECLARED {
        let found = if name.is_empty() {
            vec![table]
        } else {
            fields::tables(table, name)?
        };
        for entry in found {
            if let Some(key) = entry.keys().find(|key| !declared.contains(&key.as_str())) {
                let place = if name.is_empty() { "the header" } else { name };
                return Err(format!(
                    "{place} has the field '{key}', which schema {SCHEMA_VERSION} does not declare"
                ));
            }
        }
    }
    Ok(())
}

/// The declared schema version. A record that leaves it out is version 1.
fn schema_version(table: &Table) -> Result<u32, String> {
    match table.get("schema_version") {
        None => Ok(1),
        Some(Value::Integer(n)) => u32::try_from(*n)
            .map_err(|_| format!("field 'schema_version' is {n}, which is not a version")),
        Some(_) => Err("field 'schema_version' must be a whole number".into()),
    }
}

/// A UTC time to the second, written `2026-12-26T10:00:00Z`.
pub fn parse_stamp(text: &str) -> Result<FirstSeen, String> {
    Ok(FirstSeen {
        day: utc_second_day(text)?,
        text: text.to_string(),
    })
}

/// An optional timestamp field. It must be a UTC time to the second,
/// written `YYYY-MM-DDTHH:MM:SSZ`; a local time, an offset or a fraction is refused.
fn stamp(table: &Table, key: &str) -> Result<Option<FirstSeen>, String> {
    match table.get(key) {
        None => Ok(None),
        Some(Value::Datetime(when)) => {
            let text = when.to_string();
            let day = utc_second_day(&text).map_err(|e| format!("field '{key}': {e}"))?;
            Ok(Some(FirstSeen { day, text }))
        }
        Some(_) => Err(format!(
            "field '{key}' must be a UTC time such as 2026-12-26T10:00:00Z"
        )),
    }
}

/// The calendar day of a `YYYY-MM-DDTHH:MM:SSZ` time, checked digit by digit.
fn utc_second_day(text: &str) -> Result<Date, String> {
    let shape = "DDDD-DD-DDTDD:DD:DDZ";
    let shaped = text.len() == shape.len()
        && text.bytes().zip(shape.bytes()).all(|(b, s)| match s {
            b'D' => b.is_ascii_digit(),
            other => b == other,
        });
    if !shaped {
        return Err(format!(
            "'{text}' is not a UTC time to the second such as 2026-12-26T10:00:00Z"
        ));
    }
    // The TOML parser already refuses an hour past 23 or a minute past 59,
    // so only a leap second (60) reaches this check.
    if two_digits(&text[17..19]) > 59 {
        return Err(format!("'{text}' has a second that does not exist"));
    }
    Date::parse(&text[..10])
}

/// The value of two ASCII digits, already checked by the caller's shape test.
fn two_digits(pair: &str) -> u32 {
    pair.bytes().fold(0, |n, b| n * 10 + u32::from(b - b'0'))
}

/// A flag that may be left out. A missing flag reads as false.
fn optional_boolean(table: &Table, key: &str) -> Result<bool, String> {
    match table.get(key) {
        None => Ok(false),
        Some(_) => fields::boolean(table, key),
    }
}

fn count(table: &Table, key: &str) -> Result<u32, String> {
    match table.get(key) {
        None => Ok(0),
        Some(Value::Integer(n)) => {
            u32::try_from(*n).map_err(|_| format!("field '{key}' is {n}, which is not a count"))
        }
        Some(_) => Err(format!("field '{key}' must be a whole number")),
    }
}

fn reference(t: &Table) -> Result<Reference, String> {
    Ok(Reference {
        kind: fields::string(t, "type")?,
        url: defang::refang(&fields::string(t, "url")?),
    })
}

fn subject(t: &Table) -> Result<Subject, String> {
    let files = fields::tables(t, "files")?
        .into_iter()
        .map(|f| {
            if let Some(key) = f.keys().find(|key| *key != "name") {
                return Err(format!(
                    "a files entry has the field '{key}', which is not allowed; it holds a name only, because file hashes are not published"
                ));
            }
            Ok(SubjectFile {
                name: fields::string(f, "name")?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Subject {
        hub: fields::string(t, "hub")?,
        repo: fields::string(t, "repo")?,
        revision: fields::optional_string(t, "revision")?,
        files,
    })
}

fn affected(t: &Table) -> Result<Affected, String> {
    Ok(Affected {
        product: fields::string(t, "product")?,
        versions: fields::optional_string(t, "versions")?,
        fixed: fields::optional_string(t, "fixed")?,
        ids: fields::strings(t, "ids")?,
    })
}

fn source(t: &Table) -> Result<Source, String> {
    Ok(Source {
        url: defang::refang(&fields::string(t, "url")?),
        publisher: fields::string(t, "publisher")?,
        published: fields::date(t, "published")?,
        primary: fields::boolean(t, "primary")?,
        analyst: fields::text_if_present(t, "analyst")?,
    })
}

/// The lines under `heading`, up to the next `## ` heading.
pub fn section(body: &str, heading: &str) -> String {
    let mut inside = false;
    let mut out = String::new();
    for line in body.lines() {
        if line.trim_end() == heading {
            inside = true;
            continue;
        }
        if inside && line.starts_with("## ") {
            break;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const GOOD: &str = "+++\nid = \"2026-11-27-example\"\nkind = \"malicious-model\"\ntitle = \"An example\"\ndate = 2026-11-27\ndate_precision = \"day\"\ndisclosed = 2026-11-27\ncategory = [\"MT-EXEC-DESERIALISE\"]\nlayer = \"file\"\nseverity = \"critical\"\nconfidence = \"B\"\nreal_harm = \"none-known\"\npoc = true\nstatus = \"unknown\"\nstatus_checked = 2026-11-27\ndisputed = false\n\n[[subjects]]\nhub = \"huggingface\"\nrepo = \"owner/name\"\nrevision = \"\"\nfiles = [{ name = \"model.pkl\" }]\n\n[[affected]]\nproduct = \"Example runner\"\nversions = \"< 1.0\"\nfixed = \"1.0\"\nids = [\"CVE-2026-0001\"]\n\n[[sources]]\nurl = \"https://example.org/report\"\npublisher = \"Example Labs\"\npublished = 2026-11-27\nprimary = true\n+++\n\n## Summary\nFirst line.\nSecond line.\n\n## Sources\n\n## Corrections\n";

    #[test]
    fn parses_a_whole_record() {
        let r = parse(GOOD).unwrap();
        assert_eq!(r.id, "2026-11-27-example");
        assert_eq!(r.date.to_string(), "2026-11-27");
        assert!(r.poc);
        assert_eq!(r.subjects[0].files[0].name, "model.pkl");
        assert_eq!(r.affected[0].ids, vec!["CVE-2026-0001".to_string()]);
        assert_eq!(r.sources[0].publisher, "Example Labs");
        assert_eq!(r.summary(), "First line. Second line.");
        assert_eq!(r.categories, vec!["MT-EXEC-DESERIALISE".to_string()]);
    }

    #[test]
    fn a_record_without_lists_parses_with_empty_lists() {
        let text =
            GOOD.split("\n[[subjects]]").next().unwrap().to_string() + "\n+++\n\n## Summary\nX.\n";
        let r = parse(&text).unwrap();
        assert!(r.subjects.is_empty());
        assert!(r.affected.is_empty());
        assert!(r.sources.is_empty());
    }

    #[test]
    fn refuses_a_missing_opening_or_closing_fence() {
        assert!(parse("no header here").unwrap_err().contains("+++"));
        assert!(parse("+++\nid = \"x\"\n")
            .unwrap_err()
            .contains("not closed"));
    }

    #[test]
    fn refuses_a_header_that_is_not_toml() {
        let err = parse("+++\nid = \n+++\n").unwrap_err();
        assert!(err.contains("not valid"));
    }

    #[test]
    fn names_a_field_with_the_wrong_type() {
        let bad = GOOD.replace("poc = true", "poc = \"yes\"");
        assert!(parse(&bad).unwrap_err().contains("'poc'"));
    }

    #[test]
    fn names_a_bad_nested_field() {
        let bad = GOOD.replace("primary = true", "primary = 1");
        assert!(parse(&bad).unwrap_err().contains("'primary'"));
        let no_name = GOOD.replace("name = \"model.pkl\"", "label = \"model.pkl\"");
        assert!(parse(&no_name).unwrap_err().contains("'label'"));
        let empty = GOOD.replace("{ name = \"model.pkl\" }", "{}");
        assert!(parse(&empty).unwrap_err().contains("'name'"));
        let hashed = GOOD.replace("{ name", "{ sha256 = \"x\", name");
        assert!(parse(&hashed)
            .unwrap_err()
            .contains("file hashes are not published"));
    }

    #[test]
    fn a_top_level_list_that_is_not_a_list_of_tables_is_refused() {
        let bad = GOOD.replace(
            "id = \"2026-11-27-example\"",
            "id = \"2026-11-27-example\"\nsources = 3",
        );
        assert!(parse(&bad).is_err());
    }

    #[test]
    fn a_missing_summary_gives_empty_text() {
        let text = GOOD.replace("## Summary", "## Other");
        assert_eq!(parse(&text).unwrap().summary(), "");
    }

    #[test]
    fn reads_a_schema_version_and_an_indicators_table() {
        let text = GOOD
            .replace(
                "id = \"2026-11-27-example\"\n",
                "id = \"2026-11-27-example\"\nschema_version = 2\n",
            )
            .replace(
                "primary = true\n+++",
                "primary = true\n\n[indicators.network]\ndomain = [\"evil[.]example\"]\n+++",
            );
        let r = parse(&text).unwrap();
        assert_eq!(r.schema_version, 2);
        assert_eq!(r.indicators.unwrap().network.domain, ["evil[.]example"]);
        assert_eq!(parse(GOOD).unwrap().schema_version, 1);
        assert!(parse(GOOD).unwrap().indicators.is_none());
    }

    #[test]
    fn refuses_a_schema_version_that_is_not_a_whole_number() {
        let text = GOOD.replace(
            "id = \"2026-11-27-example\"\n",
            "id = \"2026-11-27-example\"\nschema_version = \"2\"\n",
        );
        assert!(parse(&text).unwrap_err().contains("'schema_version'"));
        let negative = GOOD.replace(
            "id = \"2026-11-27-example\"\n",
            "id = \"2026-11-27-example\"\nschema_version = -1\n",
        );
        assert!(parse(&negative).unwrap_err().contains("is -1"));
    }

    #[test]
    fn reads_withdrawal_fields_and_refuses_a_scalar_evidence() {
        let plain = parse(GOOD).unwrap();
        assert!(!plain.withdrawn);
        assert!(plain.withdrawn_on.is_none());
        assert!(plain.evidence.is_none());
        let scalar = GOOD.replace("disputed = false\n", "disputed = false\nevidence = 3\n");
        assert!(parse(&scalar)
            .unwrap_err()
            .contains("'evidence' must be a table"));
        let withdrawn = GOOD.replace(
            "disputed = false\n",
            "disputed = false\nwithdrawn = true\nwithdrawn_on = 2026-12-01\n",
        );
        let found = parse(&withdrawn).unwrap();
        assert!(found.withdrawn);
        assert_eq!(found.withdrawn_on.unwrap().to_string(), "2026-12-01");
    }

    #[test]
    fn a_source_reads_its_analyst_only_when_set() {
        assert_eq!(parse(GOOD).unwrap().sources[0].analyst, None);
        let named = GOOD.replace(
            "primary = true\n+++",
            "primary = true\nanalyst = \"Jane Analyst\"\n+++",
        );
        assert_eq!(
            parse(&named).unwrap().sources[0].analyst.as_deref(),
            Some("Jane Analyst")
        );
        let scalar = GOOD.replace("primary = true\n+++", "primary = true\nanalyst = 3\n+++");
        assert!(parse(&scalar).unwrap_err().contains("'analyst'"));
    }

    fn with_first_seen(value: &str) -> String {
        GOOD.replace(
            "disputed = false\n",
            &format!("disputed = false\nfirst_seen = {value}\n"),
        )
    }

    #[test]
    fn first_seen_is_optional_and_read_to_the_second() {
        assert!(parse(GOOD).unwrap().first_seen.is_none());
        let found = parse(&with_first_seen("2026-12-26T10:00:00Z")).unwrap();
        let seen = found.first_seen.unwrap();
        assert_eq!(seen.text, "2026-12-26T10:00:00Z");
        assert_eq!(seen.day.to_string(), "2026-12-26");
    }

    #[test]
    fn first_seen_refuses_anything_but_a_utc_time_to_the_second() {
        for bad in [
            "2026-12-26",
            "2026-12-26T10:00:00",
            "2026-12-26T10:00:00+00:00",
            "2026-12-26T10:00:00.5Z",
            "2026-02-30T10:00:00Z",
            "2026-12-26T24:00:00Z",
            "2026-12-26T10:60:00Z",
            "2026-12-26T10:00:60Z",
        ] {
            let err = parse(&with_first_seen(bad)).unwrap_err();
            assert!(
                err.contains("'first_seen'") || err.contains("not valid"),
                "{bad}: {err}"
            );
        }
    }

    #[test]
    fn first_seen_must_be_a_time_not_text_or_a_number() {
        let text = GOOD.replace(
            "disputed = false\n",
            "disputed = false\nfirst_seen = \"2026-12-26T10:00:00Z\"\n",
        );
        assert!(parse(&text).unwrap_err().contains("must be a UTC time"));
        let number = GOOD.replace("disputed = false\n", "disputed = false\nfirst_seen = 3\n");
        assert!(parse(&number).unwrap_err().contains("must be a UTC time"));
    }

    #[test]
    fn section_stops_at_the_next_heading() {
        let body = "## A\none\n## B\ntwo\n";
        assert_eq!(section(body, "## A"), "one\n");
        assert_eq!(section(body, "## C"), "");
    }
}
