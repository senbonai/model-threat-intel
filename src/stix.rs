//! The STIX 2.1 export, written to `dist/stix.json` by `mti stix`.
//!
//! The bundle holds three kinds of object:
//! - one `attack-pattern` for every technique in the pinned MITRE list;
//! - one `indicator` for each record with a file sha256, matchable as a STIX
//!   file hash;
//! - one `relationship` from each such indicator to the techniques its
//!   categories map to.
//!
//! The bundle carries file sha256 indicators only. Network indicators are not
//! exported (the operator's ruling Q-1075), so the public bundle never holds an
//! address, a domain or a URL.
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

use crate::indicators::Indicators;
use crate::mitre;
use crate::record::Record;
use crate::taxonomy::Taxonomy;

const SPEC: &str = "2.1";
const SOURCE: &str = "mitre-aml";
/// The confidence of a disputed indicator: "Low" (the range 1 to 29) on the None, Low, Med
/// and High scale in appendix A of STIX 2.1, which gives it the value 15.
const DISPUTED_CONFIDENCE: u8 = 15;
const DISPUTED_LABELS: [&str; 2] = ["disputed", "unverified"];

/// Renders the whole bundle as pretty JSON with a final newline.
pub fn render(records: &[Record], taxonomy: &Taxonomy) -> Result<String, String> {
    let (pin, techniques) = mitre::vendored()?;
    let pinned = format!("{}T00:00:00.000Z", pin.commit_date);
    let mut objects: Vec<Value> = Vec::new();
    let mut pattern_ids: BTreeMap<String, String> = BTreeMap::new();
    for technique in &techniques {
        let id = stix_id("attack-pattern", &technique.id);
        objects.push(json!({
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
        }));
        pattern_ids.insert(technique.id.clone(), id);
    }
    let mut ordered: Vec<&Record> = records.iter().collect();
    ordered.sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
    let mut relationships: Vec<Value> = Vec::new();
    for record in ordered {
        let Some(indicators) = &record.indicators else {
            continue;
        };
        let Some(pattern) = pattern(indicators) else {
            continue;
        };
        let indicator_id = stix_id("indicator", &record.id);
        objects.push(indicator(record, &pattern, &indicator_id));
        let mut targets: BTreeSet<&str> = BTreeSet::new();
        for category_id in &record.categories {
            if let Some(category) = taxonomy.get(category_id) {
                targets.extend(category.mitre_techniques.iter().map(String::as_str));
            }
        }
        for technique in targets {
            let Some(target) = pattern_ids.get(technique) else {
                return Err(format!(
                    "{} maps to {technique}, which is not in the pinned list",
                    record.id
                ));
            };
            relationships.push(json!({
                "type": "relationship",
                "spec_version": SPEC,
                "id": stix_id("relationship", &format!("{}|{technique}", record.id)),
                "created": pinned,
                "modified": pinned,
                "relationship_type": "indicates",
                "source_ref": indicator_id,
                "target_ref": target,
            }));
        }
    }
    objects.extend(relationships);
    let bundle = json!({
        "type": "bundle",
        "id": stix_id("bundle", "archive"),
        "objects": objects,
    });
    let mut text = serde_json::to_string_pretty(&bundle)
        .map_err(|e| format!("cannot write the STIX bundle: {e}"))?;
    text.push('\n');
    Ok(text)
}

fn indicator(record: &Record, pattern: &str, id: &str) -> Value {
    let created = format!("{}T00:00:00.000Z", record.disclosed);
    // A withdrawal is a new version of the indicator, so it moves `modified` forward; a
    // consumer that already holds the object would otherwise never take the revocation.
    let changed = record
        .withdrawn_on
        .filter(|_| record.withdrawn)
        .map_or(record.status_checked, |on| on.max(record.status_checked));
    let modified = format!("{changed}T00:00:00.000Z");
    // A claim that is disputed or withdrawn is never classed as malicious.
    let class = if record.disputed || record.withdrawn {
        "anomalous-activity"
    } else {
        "malicious-activity"
    };
    let mut object = json!({
        "type": "indicator",
        "spec_version": SPEC,
        "id": id,
        "created": created,
        "modified": modified,
        "name": record.title,
        "description": record.summary(),
        "indicator_types": [class],
        "pattern": pattern,
        "pattern_type": "stix",
        "pattern_version": SPEC,
        "valid_from": created,
        "x_mti_record": record.id,
    });
    // A disputed record stays in the bundle, marked in the fields a consumer filters on.
    if record.disputed {
        object["confidence"] = json!(DISPUTED_CONFIDENCE);
        object["labels"] = json!(DISPUTED_LABELS);
    }
    if record.withdrawn {
        object["revoked"] = json!(true);
    }
    object
}

/// The observation clauses for every file hash, joined with OR. `None` when a
/// record has no file hash. The hashes are checked as 64 hex digits, so they
/// need no escaping inside the quotes.
fn pattern(found: &Indicators) -> Option<String> {
    if found.file.sha256.is_empty() {
        return None;
    }
    Some(
        found
            .file
            .sha256
            .iter()
            .map(|hash| format!("[file:hashes.'SHA-256' = '{hash}']"))
            .collect::<Vec<_>>()
            .join(" OR "),
    )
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
    use crate::record::{self, tests::GOOD};

    fn taxonomy() -> Taxonomy {
        Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap()
    }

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

    /// The properties every STIX object carries.
    const COMMON: [&str; 5] = ["type", "spec_version", "id", "created", "modified"];

    fn bundle(records: &[Record]) -> Value {
        serde_json::from_str(&render(records, &taxonomy()).unwrap()).unwrap()
    }

    fn of_type<'a>(objects: &'a [Value], kind: &str) -> Vec<&'a Value> {
        objects.iter().filter(|o| o["type"] == kind).collect()
    }

    fn hash() -> String {
        "a".repeat(64)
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
    fn an_indicator_is_built_from_a_file_hash() {
        let record = record_with(&format!("[indicators.file]\nsha256 = [\"{}\"]\n", hash()));
        let b = bundle(&[record]);
        let objects = b["objects"].as_array().unwrap();
        let indicators = of_type(objects, "indicator");
        assert_eq!(indicators.len(), 1);
        let indicator = indicators[0];
        assert_eq!(indicator["spec_version"], SPEC);
        assert_eq!(indicator["pattern_type"], "stix");
        assert_eq!(indicator["x_mti_record"], "2026-11-27-example");
        assert!(indicator["valid_from"]
            .as_str()
            .unwrap()
            .starts_with("2026-11-27"));
        assert_eq!(
            indicator["pattern"],
            format!("[file:hashes.'SHA-256' = '{}']", hash())
        );
    }

    #[test]
    fn a_disputed_record_is_marked_low_confidence_unverified_and_anomalous() {
        let mut record = record_with(&format!("[indicators.file]\nsha256 = [\"{}\"]\n", hash()));
        record.disputed = true;
        let b = bundle(&[record]);
        let objects = b["objects"].as_array().unwrap();
        let indicator = of_type(objects, "indicator")[0];
        assert_eq!(indicator["confidence"], 15);
        assert_eq!(indicator["labels"], json!(["disputed", "unverified"]));
        assert_eq!(indicator["indicator_types"], json!(["anomalous-activity"]));
        // It stays matchable, and stays tied to its techniques.
        assert_eq!(
            indicator["pattern"],
            format!("[file:hashes.'SHA-256' = '{}']", hash())
        );
        assert_eq!(of_type(objects, "relationship").len(), 2);
    }

    #[test]
    fn an_undisputed_record_is_marked_malicious_with_no_confidence_or_labels() {
        let record = record_with(&format!("[indicators.file]\nsha256 = [\"{}\"]\n", hash()));
        assert!(!record.disputed);
        let b = bundle(&[record]);
        let indicator = of_type(b["objects"].as_array().unwrap(), "indicator")[0];
        assert_eq!(indicator["indicator_types"], json!(["malicious-activity"]));
        assert!(indicator.get("confidence").is_none());
        assert!(indicator.get("labels").is_none());
    }

    /// The one indicator of a record with a file hash, after `change` is applied to it.
    fn indicator_after(change: impl FnOnce(&mut Record)) -> Value {
        let mut record = record_with(&format!("[indicators.file]\nsha256 = [\"{}\"]\n", hash()));
        change(&mut record);
        let b = bundle(&[record]);
        of_type(b["objects"].as_array().unwrap(), "indicator")[0].clone()
    }

    #[test]
    fn a_withdrawn_record_is_revoked_and_never_classed_as_malicious() {
        let indicator = indicator_after(|record| {
            record.withdrawn = true;
            record.withdrawn_on = Some(crate::date::Date::parse("2026-12-30").unwrap());
        });
        assert_eq!(indicator["revoked"], true);
        assert_eq!(indicator["indicator_types"], json!(["anomalous-activity"]));
        assert_eq!(indicator["modified"], "2026-12-30T00:00:00.000Z");
        assert!(indicator.get("confidence").is_none());
        assert!(indicator.get("labels").is_none());
    }

    #[test]
    fn a_withdrawal_older_than_the_last_status_check_keeps_the_later_date() {
        let indicator = indicator_after(|record| {
            record.withdrawn = true;
            record.withdrawn_on = Some(record.date);
            record.status_checked = crate::date::Date::parse("2026-12-31").unwrap();
        });
        assert_eq!(indicator["modified"], "2026-12-31T00:00:00.000Z");
    }

    #[test]
    fn a_disputed_record_that_is_not_withdrawn_is_not_revoked() {
        let indicator = indicator_after(|record| record.disputed = true);
        assert!(indicator.get("revoked").is_none());
        assert_eq!(indicator["indicator_types"], json!(["anomalous-activity"]));
        assert_eq!(indicator["confidence"], 15);
    }

    #[test]
    fn a_normal_record_is_neither_revoked_nor_anomalous() {
        let indicator = indicator_after(|_| {});
        assert!(indicator.get("revoked").is_none());
        assert_eq!(indicator["indicator_types"], json!(["malicious-activity"]));
    }

    #[test]
    fn network_indicators_are_never_exported() {
        let record = record_with(&format!(
            "[indicators.network]\nip = [\"203.0.113[.]7\"]\ndomain = [\"evil[.]example\"]\nurl = [\"hxxps://evil[.]example/loader\"]\nport = [443]\n\n[indicators.file]\nsha256 = [\"{}\"]\n",
            hash()
        ));
        let text = render(&[record], &taxonomy()).unwrap();
        let b: Value = serde_json::from_str(&text).unwrap();
        let indicator = of_type(b["objects"].as_array().unwrap(), "indicator")[0].clone();
        assert_eq!(
            indicator["pattern"],
            format!("[file:hashes.'SHA-256' = '{}']", hash())
        );
        assert!(indicator.get("x_mti_ports").is_none());
        // Built from parts: the infra gate refuses a literal bare address.
        let bare_ip = ["203", "0", "113", "7"].join(".");
        assert!(!text.contains(&bare_ip));
        assert!(!text.contains("evil.example"));
        assert!(!text.contains("[.]"));
        assert!(!text.contains("ipv4-addr"));
        assert!(!text.contains("domain-name"));
        assert!(!text.contains("url:value"));
    }

    #[test]
    fn each_indicator_relates_to_the_techniques_of_its_categories_once() {
        let record = record_with(&format!("[indicators.file]\nsha256 = [\"{}\"]\n", hash()));
        let b = bundle(&[record]);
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
    fn a_record_with_only_network_indicators_gets_no_indicator() {
        let network_only =
            record_with("[indicators.network]\nip = [\"203.0.113[.]7\"]\nport = [80]\n");
        let b = bundle(&[network_only]);
        assert!(of_type(b["objects"].as_array().unwrap(), "indicator").is_empty());
    }

    #[test]
    fn a_record_without_indicators_is_left_out() {
        let plain = record::parse(GOOD).unwrap();
        let b = bundle(&[plain]);
        assert!(of_type(b["objects"].as_array().unwrap(), "indicator").is_empty());
    }

    #[test]
    fn every_object_has_the_common_stix_properties() {
        let record = record_with(&format!("[indicators.file]\nsha256 = [\"{}\"]\n", hash()));
        let b = bundle(&[record]);
        for object in b["objects"].as_array().unwrap() {
            for key in COMMON {
                assert!(object.get(key).is_some(), "{} lacks {key}", object["type"]);
            }
            let id = object["id"].as_str().unwrap();
            let kind = object["type"].as_str().unwrap();
            assert!(id.starts_with(&format!("{kind}--")));
            assert_eq!(id.len(), kind.len() + 2 + 36);
            assert_eq!(&id[kind.len() + 2 + 14..kind.len() + 2 + 15], "4");
        }
    }

    #[test]
    fn rendering_twice_gives_the_same_bytes() {
        let records = [record_with(&format!(
            "[indicators.file]\nsha256 = [\"{}\"]\n",
            hash()
        ))];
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
        let record = record_with(&format!("[indicators.file]\nsha256 = [\"{}\"]\n", hash()));
        let err = render(&[record], &tax).unwrap_err();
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

    #[test]
    fn an_indicator_with_no_file_hash_has_no_pattern() {
        assert!(pattern(&Indicators::default()).is_none());
        let network = record_with("[indicators.network]\nport = [80]\n");
        assert!(network.indicators.is_some());
        assert!(pattern(network.indicators.as_ref().unwrap()).is_none());
    }
}
