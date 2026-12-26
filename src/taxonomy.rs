//! The category taxonomy in `taxonomy/categories.toml`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use toml::{Table, Value};

use crate::fields;
use crate::mitre;

pub const LAYERS: [&str; 5] = ["file", "template", "runner", "weights", "other"];
pub const KINDS: [&str; 4] = [
    "malicious-model",
    "runtime-vulnerability",
    "supply-chain-incident",
    "malicious-skill",
];
pub const AUTOMATION: [&str; 3] = ["static", "heuristic", "intel"];
pub const SEVERITY: [&str; 4] = ["low", "medium", "high", "critical"];
pub const SCHEMA: &str = "model-threat-categories/1";

/// One category of the scheme, with the names each vendor publishes for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub id: String,
    pub meaning: String,
    pub layer: String,
    pub kinds: Vec<String>,
    pub automation: String,
    pub severity: String,
    pub severity_note: String,
    /// The MITRE technique ids this category maps to. Empty when no technique fits.
    pub mitre_techniques: Vec<String>,
    pub vendors: BTreeMap<String, Vec<String>>,
}

/// Every category, keyed by its MT- id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Taxonomy {
    categories: BTreeMap<String, Category>,
}

impl Taxonomy {
    /// Reads and checks the taxonomy file. A missing file is a plain error.
    pub fn load(path: &Path) -> Result<Taxonomy, String> {
        let text = fs::read_to_string(path)
            .map_err(|e| format!("cannot read the category file {}: {e}", path.display()))?;
        Taxonomy::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Parses and checks the taxonomy text.
    pub fn parse(text: &str) -> Result<Taxonomy, String> {
        let table: Table = text
            .parse()
            .map_err(|e| format!("the category file is not valid TOML: {e}"))?;
        let schema = fields::string(&table, "schema")?;
        if schema != SCHEMA {
            return Err(format!("schema is '{schema}', expected '{SCHEMA}'"));
        }
        let rows = fields::tables(&table, "category")?;
        if rows.is_empty() {
            return Err("the category file lists no categories".into());
        }
        let mut categories = BTreeMap::new();
        for row in rows {
            let category = parse_category(row)?;
            if categories.contains_key(&category.id) {
                return Err(format!("category {} is listed twice", category.id));
            }
            categories.insert(category.id.clone(), category);
        }
        Ok(Taxonomy { categories })
    }

    pub fn get(&self, id: &str) -> Option<&Category> {
        self.categories.get(id)
    }

    /// Every category in id order.
    pub fn all(&self) -> impl Iterator<Item = &Category> {
        self.categories.values()
    }

    pub fn len(&self) -> usize {
        self.categories.len()
    }

    pub fn is_empty(&self) -> bool {
        self.categories.is_empty()
    }
}

fn parse_category(row: &Table) -> Result<Category, String> {
    let id = fields::string(row, "id")?;
    if !id.starts_with("MT-") || id.len() < 6 {
        return Err(format!(
            "category id '{id}' must start with MT- and name something"
        ));
    }
    let meaning = fields::string(row, "meaning")?;
    if meaning.trim().is_empty() {
        return Err(format!("{id} has an empty meaning"));
    }
    let layer = one_of(row, "layer", &LAYERS, &id)?;
    let automation = one_of(row, "automation", &AUTOMATION, &id)?;
    let severity = one_of(row, "severity", &SEVERITY, &id)?;
    let kinds = fields::strings(row, "kinds")?;
    if kinds.is_empty() {
        return Err(format!("{id} lists no kinds"));
    }
    for kind in &kinds {
        if !KINDS.contains(&kind.as_str()) {
            return Err(format!("{id} lists the unknown kind '{kind}'"));
        }
    }
    let severity_note = fields::optional_string(row, "severity_note")?;
    let mitre_techniques = parse_mitre_techniques(row, &id)?;
    let vendors = parse_vendors(row, &id)?;
    Ok(Category {
        id,
        meaning,
        layer,
        kinds,
        automation,
        severity,
        severity_note,
        mitre_techniques,
        vendors,
    })
}

/// The MITRE ids of a category. The key is required; an empty list says no technique fits.
fn parse_mitre_techniques(row: &Table, id: &str) -> Result<Vec<String>, String> {
    if !row.contains_key("mitre_techniques") {
        return Err(format!(
            "{id} has no mitre_techniques list; write mitre_techniques = [] when no technique fits"
        ));
    }
    let ids = fields::strings(row, "mitre_techniques")?;
    for technique in &ids {
        if !mitre::valid_id(technique) {
            return Err(format!(
                "{id} maps to '{technique}', which is not an MITRE technique id"
            ));
        }
    }
    Ok(ids)
}

fn one_of(row: &Table, key: &str, allowed: &[&str], id: &str) -> Result<String, String> {
    let value = fields::string(row, key)?;
    if allowed.contains(&value.as_str()) {
        Ok(value)
    } else {
        Err(format!(
            "{id} has {key} '{value}'; it must be one of {}",
            allowed.join(", ")
        ))
    }
}

fn parse_vendors(row: &Table, id: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut vendors = BTreeMap::new();
    let table = match row.get("vendors") {
        None => return Ok(vendors),
        Some(Value::Table(table)) => table,
        Some(_) => return Err(format!("{id} has a vendors entry that is not a table")),
    };
    for (vendor, names) in table {
        let list = match names {
            Value::Array(items) => items
                .iter()
                .map(|item| match item {
                    Value::String(s) => Ok(s.clone()),
                    _ => Err(format!("{id} has a non text name under {vendor}")),
                })
                .collect::<Result<Vec<String>, String>>()?,
            _ => return Err(format!("{id} has {vendor} that is not a list")),
        };
        vendors.insert(vendor.clone(), list);
    }
    Ok(vendors)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: &str = r#"
schema = "model-threat-categories/1"

[[category]]
id = "MT-TEST-ONE"
meaning = "A test category"
layer = "file"
kinds = ["malicious-model"]
automation = "static"
severity = "high"
mitre_techniques = []
[category.vendors]
jfrog = ["TEST-1"]
"#;

    fn with(replacement: (&str, &str)) -> String {
        ONE.replace(replacement.0, replacement.1)
    }

    #[test]
    fn parses_one_category_with_vendors() {
        let t = Taxonomy::parse(ONE).unwrap();
        assert_eq!(t.len(), 1);
        assert!(!t.is_empty());
        let c = t.get("MT-TEST-ONE").unwrap();
        assert_eq!(c.vendors["jfrog"], vec!["TEST-1".to_string()]);
        assert_eq!(c.severity_note, "");
        assert!(c.mitre_techniques.is_empty());
        assert_eq!(t.all().count(), 1);
    }

    #[test]
    fn reads_an_optional_severity_note() {
        let with_note = with((
            "severity = \"high\"",
            "severity = \"high\"\nseverity_note = \"x\"",
        ));
        assert_eq!(
            Taxonomy::parse(&with_note)
                .unwrap()
                .get("MT-TEST-ONE")
                .unwrap()
                .severity_note,
            "x"
        );
    }

    #[test]
    fn rejects_a_wrong_schema() {
        let err = Taxonomy::parse(&with(("/1\"", "/9\""))).unwrap_err();
        assert!(err.contains("expected"));
    }

    #[test]
    fn rejects_an_empty_file_and_bad_ids() {
        assert!(Taxonomy::parse("schema = \"model-threat-categories/1\"\n").is_err());
        assert!(Taxonomy::parse(&with(("MT-TEST-ONE", "TEST-ONE"))).is_err());
        assert!(Taxonomy::parse(&with(("MT-TEST-ONE", "MT-"))).is_err());
    }

    #[test]
    fn rejects_empty_meaning_and_unknown_enums() {
        assert!(Taxonomy::parse(&with(("A test category", "  "))).is_err());
        assert!(Taxonomy::parse(&with(("layer = \"file\"", "layer = \"disk\""))).is_err());
        assert!(
            Taxonomy::parse(&with(("automation = \"static\"", "automation = \"magic\""))).is_err()
        );
        assert!(Taxonomy::parse(&with(("severity = \"high\"", "severity = \"huge\""))).is_err());
    }

    #[test]
    fn rejects_missing_or_unknown_kinds() {
        assert!(Taxonomy::parse(&with(("kinds = [\"malicious-model\"]", "kinds = []"))).is_err());
        assert!(Taxonomy::parse(&with(("malicious-model", "open-weight"))).is_err());
    }

    #[test]
    fn rejects_bad_vendor_tables() {
        assert!(
            Taxonomy::parse(&with(("[category.vendors]", "vendors = 3\n[category.x]"))).is_err()
        );
        assert!(Taxonomy::parse(&with(("jfrog = [\"TEST-1\"]", "jfrog = \"TEST-1\""))).is_err());
        assert!(Taxonomy::parse(&with(("jfrog = [\"TEST-1\"]", "jfrog = [3]"))).is_err());
    }

    #[test]
    fn rejects_duplicate_ids_and_a_missing_file() {
        let doubled = format!("{ONE}\n[[category]]\nid = \"MT-TEST-ONE\"\nmeaning = \"b\"\nlayer = \"file\"\nkinds = [\"malicious-model\"]\nautomation = \"static\"\nseverity = \"low\"\nmitre_techniques = []\n");
        assert!(Taxonomy::parse(&doubled).unwrap_err().contains("twice"));
        let missing = Path::new("/nonexistent/mti-test/categories.toml");
        assert!(Taxonomy::load(missing).unwrap_err().contains("cannot read"));
    }

    #[test]
    fn reads_and_checks_the_mitre_list() {
        let mapped = with((
            "mitre_techniques = []",
            "mitre_techniques = [\"AML.T0011.000\"]",
        ));
        assert_eq!(
            Taxonomy::parse(&mapped)
                .unwrap()
                .get("MT-TEST-ONE")
                .unwrap()
                .mitre_techniques,
            vec!["AML.T0011.000".to_string()]
        );
        assert!(Taxonomy::parse(&with(("mitre_techniques = []", "")))
            .unwrap_err()
            .contains("no mitre_techniques list"));
        assert!(Taxonomy::parse(&with((
            "mitre_techniques = []",
            "mitre_techniques = [\"T1\"]"
        )))
        .unwrap_err()
        .contains("not an MITRE technique id"));
        assert!(Taxonomy::parse(&with((
            "mitre_techniques = []",
            "mitre_techniques = \"AML.T0011.000\""
        )))
        .is_err());
    }

    #[test]
    fn rejects_text_that_is_not_toml() {
        assert!(Taxonomy::parse("this is not toml =").is_err());
    }

    #[test]
    fn default_taxonomy_is_empty() {
        assert!(Taxonomy::default().is_empty());
    }
}
