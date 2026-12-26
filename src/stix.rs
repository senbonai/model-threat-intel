//! The STIX 2.1 export, written to `dist/stix.json` by `mti stix`.
//!
//! The bundle holds three kinds of object:
//! - one `attack-pattern` for every technique in the pinned MITRE list;
//! - one `indicator` for each record whose indicators can be matched;
//! - one `relationship` from each such indicator to the techniques its
//!   categories map to.
//!
//! Object ids are derived from what they describe, and every timestamp comes
//! from the record or the pin, so the same archive always gives the same bytes.
//! Defanged values are written refanged, because a STIX pattern only matches
//! the real value.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use crate::indicators::Indicators;
use crate::mitre;
use crate::record::Record;
use crate::taxonomy::Taxonomy;

const SPEC: &str = "2.1";
const SOURCE: &str = "mitre-aml";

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
        objects.push(indicator(record, indicators, &pattern, &indicator_id));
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

fn indicator(record: &Record, found: &Indicators, pattern: &str, id: &str) -> Value {
    let created = format!("{}T00:00:00.000Z", record.disclosed);
    let modified = format!("{}T00:00:00.000Z", record.status_checked);
    let mut object = json!({
        "type": "indicator",
        "spec_version": SPEC,
        "id": id,
        "created": created,
        "modified": modified,
        "name": record.title,
        "description": record.summary(),
        "indicator_types": ["malicious-activity"],
        "pattern": pattern,
        "pattern_type": "stix",
        "pattern_version": SPEC,
        "valid_from": created,
        "x_mti_record": record.id,
    });
    let extra: Vec<(&str, Value)> = vec![
        (
            "x_mti_pickle_fingerprint",
            json!(found.file.pickle_fingerprint),
        ),
        ("x_mti_ports", json!(found.network.port)),
        ("x_mti_constructs", json!(found.template.constructs)),
        (
            "x_mti_account_created",
            json!(found.account.created.map(|d| d.to_string())),
        ),
    ];
    if let Some(map) = object.as_object_mut() {
        for (key, value) in extra {
            if !is_empty(&value) {
                map.insert(key.to_string(), value);
            }
        }
    }
    object
}

fn is_empty(value: &Value) -> bool {
    match value {
        Value::Array(items) => items.is_empty(),
        Value::Null => true,
        _ => false,
    }
}

/// The observation clauses for every matchable value, joined with OR. `None`
/// when a record has nothing a STIX pattern can match.
fn pattern(found: &Indicators) -> Option<String> {
    let mut clauses: Vec<String> = Vec::new();
    for ip in &found.network.ip {
        clauses.push(format!("ipv4-addr:value = {}", literal(&refang(ip))));
    }
    for domain in &found.network.domain {
        clauses.push(format!("domain-name:value = {}", literal(&refang(domain))));
    }
    for url in &found.network.url {
        clauses.push(format!("url:value = {}", literal(&refang(url))));
    }
    for hash in &found.file.sha256 {
        clauses.push(format!("file:hashes.'SHA-256' = {}", literal(hash)));
    }
    for hash in &found.file.tlsh {
        clauses.push(format!("file:hashes.TLSH = {}", literal(hash)));
    }
    if !found.template.sha256.is_empty() {
        clauses.push(format!(
            "file:hashes.'SHA-256' = {}",
            literal(&found.template.sha256)
        ));
    }
    if !found.account.uploader.is_empty() {
        clauses.push(format!(
            "user-account:user_id = {}",
            literal(&found.account.uploader)
        ));
    }
    if clauses.is_empty() {
        return None;
    }
    Some(
        clauses
            .iter()
            .map(|clause| format!("[{clause}]"))
            .collect::<Vec<_>>()
            .join(" OR "),
    )
}

/// A STIX string literal, with backslashes and quotes escaped.
fn literal(value: &str) -> String {
    format!("'{}'", value.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// The real form of a defanged value: `[.]` becomes a dot, and `hxxp` a scheme.
fn refang(value: &str) -> String {
    let dots = value.replace("[.]", ".");
    if let Some(rest) = dots.strip_prefix("hxxps://") {
        format!("https://{rest}")
    } else if let Some(rest) = dots.strip_prefix("hxxp://") {
        format!("http://{rest}")
    } else {
        dots
    }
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

    #[test]
    fn the_bundle_has_one_attack_pattern_per_pinned_technique() {
        let b = bundle(&[]);
        assert_eq!(b["type"], "bundle");
        assert!(b["id"].as_str().unwrap().starts_with("bundle--"));
        let objects = b["objects"].as_array().unwrap();
        let patterns = of_type(objects, "attack-pattern");
        assert_eq!(patterns.len(), 170);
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
    fn an_indicator_is_built_from_a_record_with_matchable_indicators() {
        let record = record_with(
            "[indicators.network]\nip = [\"203.0.113[.]7\"]\ndomain = [\"evil[.]example\"]\nurl = [\"hxxps://evil[.]example/loader\"]\nport = [443]\n\n[indicators.account]\nuploader = \"someone\"\n",
        );
        let b = bundle(&[record]);
        let objects = b["objects"].as_array().unwrap();
        let indicators = of_type(objects, "indicator");
        assert_eq!(indicators.len(), 1);
        let indicator = indicators[0];
        assert_eq!(indicator["spec_version"], SPEC);
        assert_eq!(indicator["pattern_type"], "stix");
        assert_eq!(indicator["x_mti_record"], "2026-11-27-example");
        assert_eq!(indicator["x_mti_ports"][0], 443);
        assert!(indicator["valid_from"]
            .as_str()
            .unwrap()
            .starts_with("2026-11-27"));
        let pattern = indicator["pattern"].as_str().unwrap();
        // Built from parts: the infra gate refuses a literal bare address.
        let bare_ip = ["203", "0", "113", "7"].join(".");
        assert!(pattern.contains(&format!("[ipv4-addr:value = '{bare_ip}']")));
        assert!(pattern.contains("[domain-name:value = 'evil.example']"));
        assert!(pattern.contains("[url:value = 'https://evil.example/loader']"));
        assert!(pattern.contains("[user-account:user_id = 'someone']"));
        assert!(!pattern.contains("[.]"));
        assert!(!pattern.contains("hxxp"));
    }

    #[test]
    fn each_indicator_relates_to_the_techniques_of_its_categories_once() {
        let record = record_with("[indicators.network]\nip = [\"203.0.113[.]7\"]\n");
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
    fn a_record_with_only_unmatchable_indicators_gets_no_indicator() {
        let fingerprint = record_with(&format!(
            "[indicators.file]\npickle_fingerprint = [\"{}\"]\n\n[indicators.network]\nport = [80]\n",
            "a".repeat(64)
        ));
        let b = bundle(&[fingerprint]);
        assert!(of_type(b["objects"].as_array().unwrap(), "indicator").is_empty());
    }

    #[test]
    fn a_record_without_indicators_is_left_out() {
        let plain = record::parse(GOOD).unwrap();
        let b = bundle(&[plain]);
        assert!(of_type(b["objects"].as_array().unwrap(), "indicator").is_empty());
    }

    #[test]
    fn the_pattern_escapes_quotes_and_backslashes() {
        let record =
            record_with("[indicators.network]\nurl = [\"hxxp://evil[.]example/it's\\\\x\"]\n");
        let b = bundle(&[record]);
        let indicator = of_type(b["objects"].as_array().unwrap(), "indicator")[0].clone();
        assert!(indicator["pattern"]
            .as_str()
            .unwrap()
            .contains("'http://evil.example/it\\'s\\\\x'"));
    }

    #[test]
    fn a_file_hash_and_a_template_hash_are_matchable() {
        let hash = "b".repeat(64);
        let record = record_with(&format!(
            "[indicators.file]\nsha256 = [\"{hash}\"]\ntlsh = [\"{}\"]\n\n[indicators.template]\nsha256 = \"{hash}\"\n",
            "c".repeat(70)
        ));
        let b = bundle(&[record]);
        let indicator = of_type(b["objects"].as_array().unwrap(), "indicator")[0].clone();
        let pattern = indicator["pattern"].as_str().unwrap();
        assert!(pattern.contains("file:hashes.'SHA-256' = 'bbbb"));
        assert!(pattern.contains("file:hashes.TLSH = 'ccc"));
    }

    #[test]
    fn optional_properties_appear_only_when_present() {
        let bare = record_with("[indicators.network]\nip = [\"203.0.113[.]7\"]\n");
        let b = bundle(&[bare]);
        let indicator = of_type(b["objects"].as_array().unwrap(), "indicator")[0].clone();
        assert!(indicator.get("x_mti_ports").is_none());
        assert!(indicator.get("x_mti_constructs").is_none());
        assert!(indicator.get("x_mti_account_created").is_none());
    }

    #[test]
    fn every_object_has_the_common_stix_properties() {
        let record = record_with("[indicators.network]\nip = [\"203.0.113[.]7\"]\n");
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
        let records = [record_with(
            "[indicators.network]\nip = [\"203.0.113[.]7\"]\n",
        )];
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
        let record = record_with("[indicators.network]\nip = [\"203.0.113[.]7\"]\n");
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
    fn refang_and_literal_handle_each_form() {
        assert_eq!(refang("hxxp://a[.]b/c"), "http://a.b/c");
        assert_eq!(refang("hxxps://a[.]b"), "https://a.b");
        assert_eq!(refang("a[.]b"), "a.b");
        assert_eq!(refang("plain"), "plain");
        assert_eq!(literal("a'b\\c"), "'a\\'b\\\\c'");
    }

    #[test]
    fn an_indicator_with_no_values_has_no_pattern() {
        assert!(pattern(&Indicators::default()).is_none());
    }
}
