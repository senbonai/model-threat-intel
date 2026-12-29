//! The STIX 2.1 export, written to `dist/stix.json` by `mti build` and `mti stix`.
//!
//! The bundle holds three kinds of object:
//! - one `attack-pattern` for every technique in the pinned MITRE list;
//! - one `indicator` for each record that names a model repository or a file sha256;
//! - one `relationship` from each such indicator to the techniques its categories map to.
//!
//! An indicator matches the address of a Hugging Face repository, the name of a subject
//! on any other hub, and the record's file hashes. It carries the free fields only: the
//! title, category, severity, status and sources, never the summary.
//!
//! Network indicators are not exported (the operator's ruling Q-1075), so the public bundle
//! never holds an address, a domain or a URL of an attacker's own infrastructure.
//!
//! The indicator of a disputed record has a low confidence, the labels `disputed` and
//! `unverified`, and the type `anomalous-activity` (the operator's ruling Q-1103).
//! The indicator of a withdrawn record stays in the bundle with `revoked` set to true and
//! the type `anomalous-activity`.
//!
//! Object ids are derived from what they describe, and every timestamp comes
//! from the record or the pin, so the same archive always gives the same bytes.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use crate::atom::record_url;
use crate::mitre;
use crate::record::Record;
use crate::taxonomy::Taxonomy;

const SPEC: &str = "2.1";
const SOURCE: &str = "mitre-aml";
const ARCHIVE: &str = "model-threat-intel";
/// The confidence of a disputed indicator: "Low" (the range 1 to 29) on the None, Low, Med
/// and High scale in appendix A of STIX 2.1, which gives it the value 15.
const DISPUTED_CONFIDENCE: u8 = 15;
const DISPUTED_LABELS: [&str; 2] = ["disputed", "unverified"];

/// Collects the bundle one record at a time. Records must come in date then id order.
pub struct Builder<'a> {
    taxonomy: &'a Taxonomy,
    pinned: String,
    pattern_ids: BTreeMap<String, String>,
    patterns: Vec<String>,
    indicators: Vec<String>,
    relationships: Vec<String>,
}

impl<'a> Builder<'a> {
    pub fn new(taxonomy: &'a Taxonomy) -> Result<Self, String> {
        let (pin, techniques) = mitre::vendored()?;
        let pinned = format!("{}T00:00:00.000Z", pin.commit_date);
        let mut patterns = Vec::new();
        let mut pattern_ids = BTreeMap::new();
        for technique in &techniques {
            let id = stix_id("attack-pattern", &technique.id);
            patterns.push(
                json!({
                    "type": "attack-pattern",
                    "spec_version": SPEC,
                    "id": id,
                    "created": pinned,
                    "modified": pinned,
                    "name": technique.name,
                    "external_references": [{
                        "source_name": SOURCE,
                        "external_id": technique.id,
                    }],
                })
                .to_string(),
            );
            pattern_ids.insert(technique.id.clone(), id);
        }
        Ok(Builder {
            taxonomy,
            pinned,
            pattern_ids,
            patterns,
            indicators: Vec::new(),
            relationships: Vec::new(),
        })
    }

    pub fn push(&mut self, record: &Record) -> Result<(), String> {
        let Some(pattern) = pattern(record)? else {
            return Ok(());
        };
        let indicator_id = stix_id("indicator", &record.id);
        self.indicators
            .push(indicator(record, &pattern, &indicator_id).to_string());
        let mut targets: BTreeSet<&str> = BTreeSet::new();
        for category_id in &record.categories {
            if let Some(category) = self.taxonomy.get(category_id) {
                targets.extend(category.mitre_techniques.iter().map(String::as_str));
            }
        }
        for technique in targets {
            let Some(target) = self.pattern_ids.get(technique) else {
                return Err(format!(
                    "{} maps to {technique}, which is not in the pinned list",
                    record.id
                ));
            };
            self.relationships.push(
                json!({
                    "type": "relationship",
                    "spec_version": SPEC,
                    "id": stix_id("relationship", &format!("{}|{technique}", record.id)),
                    "created": self.pinned,
                    "modified": self.pinned,
                    "relationship_type": "indicates",
                    "source_ref": indicator_id,
                    "target_ref": target,
                })
                .to_string(),
            );
        }
        Ok(())
    }

    /// The whole bundle, one object to a line so that the file stays small and reads well in a diff.
    pub fn finish(self) -> String {
        let objects: Vec<String> = [self.patterns, self.indicators, self.relationships].concat();
        format!(
            "{{\"type\":\"bundle\",\"id\":\"{}\",\"objects\":[\n{}\n]}}\n",
            stix_id("bundle", "archive"),
            objects.join(",\n")
        )
    }
}

/// Renders the whole bundle from records in any order.
pub fn render(records: &[Record], taxonomy: &Taxonomy) -> Result<String, String> {
    let mut ordered: Vec<&Record> = records.iter().collect();
    ordered.sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
    let mut builder = Builder::new(taxonomy)?;
    for record in ordered {
        builder.push(record)?;
    }
    Ok(builder.finish())
}

fn indicator(record: &Record, pattern: &str, id: &str) -> Value {
    let created = format!("{}T00:00:00.000Z", record.disclosed);
    // A withdrawal is a new version of the indicator, so it moves `modified` forward; a
    // consumer that already holds the object would otherwise never take the revocation.
    // STIX also refuses a `modified` that comes before `created`.
    let changed = record
        .withdrawn_on
        .filter(|_| record.withdrawn)
        .map_or(record.status_checked, |on| on.max(record.status_checked))
        .max(record.disclosed);
    let modified = format!("{changed}T00:00:00.000Z");
    // A claim that is disputed or withdrawn is never classed as malicious.
    let class = if record.disputed || record.withdrawn {
        "anomalous-activity"
    } else {
        "malicious-activity"
    };
    let mut labels: Vec<String> = Vec::new();
    if record.disputed {
        labels.extend(DISPUTED_LABELS.map(String::from));
    }
    labels.extend(record.categories.iter().cloned());
    labels.push(format!("severity:{}", record.severity));
    labels.push(format!("status:{}", record.status));
    if record.poc {
        labels.push("proof-of-concept".to_string());
    }
    let mut references = vec![json!({
        "source_name": ARCHIVE,
        "external_id": record.id,
        "url": record_url(record),
    })];
    references.extend(
        record
            .sources
            .iter()
            .map(|source| json!({"source_name": source.publisher, "url": source.url})),
    );
    let mut object = json!({
        "type": "indicator",
        "spec_version": SPEC,
        "id": id,
        "created": created,
        "modified": modified,
        "name": record.title,
        "indicator_types": [class],
        "pattern": pattern,
        "pattern_type": "stix",
        "pattern_version": SPEC,
        "valid_from": created,
        "labels": labels,
        "external_references": references,
        "x_mti_record": record.id,
    });
    // A disputed record stays in the bundle, marked in the fields a consumer filters on.
    if record.disputed {
        object["confidence"] = json!(DISPUTED_CONFIDENCE);
    }
    if record.withdrawn {
        object["revoked"] = json!(true);
    }
    object
}

/// Text made safe inside a quoted STIX pattern string.
fn quoted(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\'', "\\'")
}

/// The observation clause for a Hugging Face repository: its page, or anything below it,
/// which covers file downloads and git clones. `[.]` stands for a literal dot, so the
/// expression needs no backslash.
fn hugging_face_clause(record: &str, repo: &str) -> Result<String, String> {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/');
    if !repo.chars().all(plain) {
        return Err(format!(
            "{record}: the repo '{repo}' has a character a Hugging Face name cannot hold"
        ));
    }
    let address = format!("https://huggingface.co/{repo}");
    let below = address.replace('.', "[.]");
    Ok(format!(
        "[url:value = '{address}' OR url:value MATCHES '^{below}([.]git)?[/?#]']"
    ))
}

/// The observation clauses for every subject and file hash, joined with OR. `None` when a
/// record has neither. The hashes are checked as 64 hex digits, so they need no escaping.
fn pattern(record: &Record) -> Result<Option<String>, String> {
    let mut clauses: Vec<String> = Vec::new();
    for subject in &record.subjects {
        let clause = if subject.hub == "huggingface" {
            hugging_face_clause(&record.id, &subject.repo)?
        } else {
            format!("[software:name = '{}']", quoted(&subject.repo))
        };
        if !clauses.contains(&clause) {
            clauses.push(clause);
        }
    }
    if let Some(found) = &record.indicators {
        clauses.extend(
            found
                .file
                .sha256
                .iter()
                .map(|hash| format!("[file:hashes.'SHA-256' = '{hash}']")),
        );
    }
    Ok((!clauses.is_empty()).then(|| clauses.join(" OR ")))
}

/// A deterministic id in the UUID form STIX uses. It is built from the object
/// kind and a key, so the same key always gives the same id.
fn stix_id(kind: &str, key: &str) -> String {
    let text = format!("mti:{kind}:{key}");
    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&fnv1a(text.as_bytes(), 0xcbf2_9ce4_8422_2325).to_be_bytes());
    bytes[8..].copy_from_slice(&fnv1a(text.as_bytes(), 0x9e37_79b9_7f4a_7c15).to_be_bytes());
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "{kind}--{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

fn fnv1a(data: &[u8], seed: u64) -> u64 {
    let mut hash = seed;
    for byte in data {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Date;
    use crate::record::{self, tests::GOOD};

    fn taxonomy() -> Taxonomy {
        Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap()
    }

    const REPO_CLAUSE: &str = "[url:value = 'https://huggingface.co/owner/name' OR url:value MATCHES '^https://huggingface[.]co/owner/name([.]git)?[/?#]']";

    /// GOOD with an indicators body added to its header.
    fn record_with(indicators: &str) -> Record {
        let text = GOOD
            .replace(
                "id = \"2026-11-27-example\"\n",
                "id = \"2026-11-27-example\"\nschema_version = 2\n",
            )
            .replace(
                "primary = true\n+++",
                &format!("primary = true\n\n{indicators}\n+++"),
            );
        record::parse(&text).unwrap()
    }

    fn hashed() -> Record {
        record_with(&format!("[indicators.file]\nsha256 = [\"{}\"]\n", hash()))
    }

    fn hash() -> String {
        "a".repeat(64)
    }

    /// The properties every STIX object carries.
    const COMMON: [&str; 5] = ["type", "spec_version", "id", "created", "modified"];

    fn bundle(records: &[Record]) -> Value {
        serde_json::from_str(&render(records, &taxonomy()).unwrap()).unwrap()
    }

    fn of_type<'a>(objects: &'a [Value], kind: &str) -> Vec<&'a Value> {
        objects.iter().filter(|o| o["type"] == kind).collect()
    }

    /// The one indicator of a record with a file hash, after `change` is applied to it.
    fn indicator_after(change: impl FnOnce(&mut Record)) -> Value {
        let mut record = hashed();
        change(&mut record);
        let b = bundle(&[record]);
        of_type(b["objects"].as_array().unwrap(), "indicator")[0].clone()
    }

    #[test]
    fn the_bundle_has_one_attack_pattern_per_pinned_technique() {
        let b = bundle(&[]);
        assert_eq!(b["type"], "bundle");
        assert!(b["id"].as_str().unwrap().starts_with("bundle--"));
        let objects = b["objects"].as_array().unwrap();
        let patterns = of_type(objects, "attack-pattern");
        assert_eq!(patterns.len(), 240);
        for pattern in &patterns {
            assert_eq!(pattern["spec_version"], SPEC);
            assert!(pattern["id"]
                .as_str()
                .unwrap()
                .starts_with("attack-pattern--"));
            assert_eq!(pattern["external_references"][0]["source_name"], SOURCE);
            let external = pattern["external_references"][0]["external_id"]
                .as_str()
                .unwrap();
            assert!(mitre::valid_id(external));
            assert!(!pattern["name"].as_str().unwrap().is_empty());
            assert_eq!(pattern["created"], "2026-12-23T00:00:00.000Z");
        }
        assert!(of_type(objects, "indicator").is_empty());
        assert!(of_type(objects, "relationship").is_empty());
    }

    #[test]
    fn a_repository_and_a_file_hash_are_both_matched() {
        let indicator = indicator_after(|_| {});
        assert_eq!(indicator["spec_version"], SPEC);
        assert_eq!(indicator["pattern_type"], "stix");
        assert_eq!(indicator["x_mti_record"], "2026-11-27-example");
        assert!(indicator["valid_from"]
            .as_str()
            .unwrap()
            .starts_with("2026-11-27"));
        assert_eq!(
            indicator["pattern"],
            format!("{REPO_CLAUSE} OR [file:hashes.'SHA-256' = '{}']", hash())
        );
    }

    #[test]
    fn a_reported_repository_needs_no_indicators_table() {
        let b = bundle(&[record::parse(GOOD).unwrap()]);
        let indicator = of_type(b["objects"].as_array().unwrap(), "indicator")[0];
        assert_eq!(indicator["pattern"], REPO_CLAUSE);
    }

    #[test]
    fn a_dot_in_a_name_is_literal_in_the_expression() {
        let indicator = indicator_after(|r| r.subjects[0].repo = "o.w/n_a-me".into());
        assert!(indicator["pattern"]
            .as_str()
            .unwrap()
            .contains("MATCHES '^https://huggingface[.]co/o[.]w/n_a-me([.]git)?[/?#]'"));
    }

    #[test]
    fn a_name_that_could_break_out_of_the_pattern_is_refused() {
        let mut record = hashed();
        record.subjects[0].repo = "owner/na'me".into();
        let reason = render(&[record], &taxonomy()).unwrap_err();
        assert!(reason.contains("2026-11-27-example"), "{reason}");
    }

    #[test]
    fn another_hub_is_matched_by_name_and_a_repeated_subject_once() {
        let indicator = indicator_after(|r| {
            r.subjects[0].hub = "npm".into();
            r.subjects[0].repo = "a'b\\c".into();
            let again = r.subjects[0].clone();
            r.subjects.push(again);
            r.indicators = None;
        });
        assert_eq!(indicator["pattern"], "[software:name = 'a\\'b\\\\c']");
    }

    #[test]
    fn only_free_fields_are_carried() {
        let mut record = hashed();
        record.poc = true;
        let text = render(&[record], &taxonomy()).unwrap();
        assert!(!text.contains("First line."), "no summary");
        assert!(!text.contains("model.pkl"), "no file name");
        let b: Value = serde_json::from_str(&text).unwrap();
        let indicator = of_type(b["objects"].as_array().unwrap(), "indicator")[0];
        assert!(indicator.get("description").is_none());
        assert_eq!(
            indicator["labels"],
            json!([
                "MT-EXEC-DESERIALISE",
                "severity:critical",
                "status:unknown",
                "proof-of-concept"
            ])
        );
        let references = indicator["external_references"].as_array().unwrap();
        assert_eq!(references[0]["external_id"], "2026-11-27-example");
        assert_eq!(references[1]["source_name"], "Example Labs");
        assert_eq!(references[1]["url"], "https://example.org/report");
    }

    #[test]
    fn a_disputed_record_is_marked_low_confidence_unverified_and_anomalous() {
        let mut record = hashed();
        record.disputed = true;
        let b = bundle(&[record]);
        let objects = b["objects"].as_array().unwrap();
        let indicator = of_type(objects, "indicator")[0];
        assert_eq!(indicator["confidence"], 15);
        assert_eq!(indicator["labels"][0], "disputed");
        assert_eq!(indicator["labels"][1], "unverified");
        assert_eq!(indicator["indicator_types"], json!(["anomalous-activity"]));
        assert!(indicator.get("revoked").is_none());
        // It stays matchable, and stays tied to its techniques.
        assert!(indicator["pattern"].as_str().unwrap().contains(&hash()));
        assert_eq!(of_type(objects, "relationship").len(), 2);
    }

    #[test]
    fn an_undisputed_record_is_marked_malicious_with_no_confidence() {
        let indicator = indicator_after(|_| {});
        assert_eq!(indicator["indicator_types"], json!(["malicious-activity"]));
        assert!(indicator.get("confidence").is_none());
        assert!(indicator.get("revoked").is_none());
        assert!(!indicator["labels"]
            .as_array()
            .unwrap()
            .contains(&json!("disputed")));
    }

    #[test]
    fn a_withdrawn_record_is_revoked_and_never_classed_as_malicious() {
        let indicator = indicator_after(|record| {
            record.withdrawn = true;
            record.withdrawn_on = Some(Date::parse("2026-12-30").unwrap());
        });
        assert_eq!(indicator["revoked"], true);
        assert_eq!(indicator["indicator_types"], json!(["anomalous-activity"]));
        assert_eq!(indicator["modified"], "2026-12-30T00:00:00.000Z");
        assert!(indicator.get("confidence").is_none());
    }

    #[test]
    fn a_withdrawal_older_than_the_last_status_check_keeps_the_later_date() {
        let indicator = indicator_after(|record| {
            record.withdrawn = true;
            record.withdrawn_on = Some(record.date);
            record.status_checked = Date::parse("2026-12-31").unwrap();
        });
        assert_eq!(indicator["modified"], "2026-12-31T00:00:00.000Z");
    }

    #[test]
    fn modified_never_comes_before_created() {
        let indicator = indicator_after(|record| {
            record.disclosed = Date::parse("2026-12-05").unwrap();
        });
        assert_eq!(indicator["modified"], indicator["created"]);
    }

    #[test]
    fn network_indicators_are_never_exported() {
        let record = record_with(&format!(
            "[indicators.network]\nip = [\"203.0.113[.]7\"]\ndomain = [\"evil[.]example\"]\nurl = [\"hxxps://evil[.]example/loader\"]\nport = [443]\n\n[indicators.file]\nsha256 = [\"{}\"]\n",
            hash()
        ));
        let text = render(&[record], &taxonomy()).unwrap();
        // Built from parts: the infra gate refuses a literal bare address.
        let bare_ip = ["203", "0", "113", "7"].join(".");
        assert!(!text.contains(&bare_ip));
        assert!(!text.contains("evil"));
        assert!(!text.contains("ipv4-addr"));
        assert!(!text.contains("domain-name"));
    }

    #[test]
    fn each_indicator_relates_to_the_techniques_of_its_categories_once() {
        let b = bundle(&[hashed()]);
        let objects = b["objects"].as_array().unwrap();
        let indicator_id = of_type(objects, "indicator")[0]["id"]
            .as_str()
            .unwrap()
            .to_string();
        let relationships = of_type(objects, "relationship");
        // GOOD maps to AML.T0011.000 and AML.T0010.003 through MT-EXEC-DESERIALISE.
        assert_eq!(relationships.len(), 2);
        let ids: BTreeSet<&str> = of_type(objects, "attack-pattern")
            .iter()
            .map(|p| p["id"].as_str().unwrap())
            .collect();
        for relationship in relationships {
            assert_eq!(relationship["relationship_type"], "indicates");
            assert_eq!(relationship["source_ref"], indicator_id.as_str());
            assert!(ids.contains(relationship["target_ref"].as_str().unwrap()));
        }
    }

    #[test]
    fn a_record_with_no_subject_and_no_hash_is_left_out() {
        let mut record = record_with("[indicators.network]\nport = [80]\n");
        record.subjects.clear();
        assert!(pattern(&record).unwrap().is_none());
        let b = bundle(&[record]);
        assert!(of_type(b["objects"].as_array().unwrap(), "indicator").is_empty());
    }

    #[test]
    fn every_object_has_the_common_stix_properties_and_a_unique_id() {
        let b = bundle(&[hashed()]);
        let mut seen = BTreeSet::new();
        for object in b["objects"].as_array().unwrap() {
            for key in COMMON {
                assert!(object.get(key).is_some(), "{} lacks {key}", object["type"]);
            }
            let id = object["id"].as_str().unwrap();
            let kind = object["type"].as_str().unwrap();
            assert!(id.starts_with(&format!("{kind}--")));
            assert_eq!(id.len(), kind.len() + 2 + 36);
            assert_eq!(&id[kind.len() + 2 + 14..kind.len() + 2 + 15], "4");
            assert!(seen.insert(id.to_string()));
        }
    }

    #[test]
    fn rendering_twice_gives_the_same_bytes() {
        let records = [hashed()];
        assert_eq!(
            render(&records, &taxonomy()).unwrap(),
            render(&records, &taxonomy()).unwrap()
        );
    }

    #[test]
    fn a_category_naming_an_unpinned_technique_is_refused() {
        let text = include_str!("../taxonomy/categories.toml").replacen(
            "mitre_techniques = [\"AML.T0011.000\", \"AML.T0010.003\"]",
            "mitre_techniques = [\"AML.T9999\"]",
            1,
        );
        let tax = Taxonomy::parse(&text).unwrap();
        let err = render(&[hashed()], &tax).unwrap_err();
        assert!(err.contains("AML.T9999"));
        assert!(err.contains("not in the pinned list"));
    }

    #[test]
    fn stix_ids_are_uuid_shaped_and_stable() {
        let id = stix_id("indicator", "x");
        assert_eq!(id, stix_id("indicator", "x"));
        assert_ne!(id, stix_id("indicator", "y"));
        assert!(id.starts_with("indicator--"));
        let parts: Vec<&str> = id["indicator--".len()..].split('-').collect();
        let lengths: Vec<usize> = parts.iter().map(|p| p.len()).collect();
        assert_eq!(lengths, vec![8, 4, 4, 4, 12]);
    }
}
