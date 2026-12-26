//! The MITRE technique list, vendored in `taxonomy/mitre/techniques.toml`.
//!
//! The file holds only the id and the name of each technique, from the
//! pinned commit recorded in it. The categories refer to these ids, and a
//! test fails if a category names an id that is not in this list.

use toml::Table;

use crate::fields;

/// The vendored list, compiled in so the tool never reads it from elsewhere.
const VENDORED: &str = include_str!("../taxonomy/mitre/techniques.toml");
const SCHEMA: &str = "mitre-techniques/1";

/// One MITRE technique or sub-technique.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Technique {
    pub id: String,
    pub name: String,
}

/// The pinned MITRE release and commit the vendored list came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    pub version: String,
    pub commit: String,
    pub commit_date: String,
}

/// The pinned release and every technique in it, in the order the file lists them.
pub fn vendored() -> Result<(Pin, Vec<Technique>), String> {
    parse(VENDORED)
}

/// Reads a vendored list. Each technique id must look like `AML.Txxxx` or
/// `AML.Txxxx.yyy`, and no id may be listed twice.
pub fn parse(text: &str) -> Result<(Pin, Vec<Technique>), String> {
    let table: Table = text
        .parse()
        .map_err(|e| format!("the MITRE list is not valid TOML: {e}"))?;
    let schema = fields::string(&table, "schema")?;
    if schema != SCHEMA {
        return Err(format!(
            "the MITRE list schema is '{schema}', expected '{SCHEMA}'"
        ));
    }
    let pin = Pin {
        version: fields::string(&table, "catalogue_version")?,
        commit: fields::string(&table, "commit")?,
        commit_date: fields::string(&table, "commit_date")?,
    };
    let mut techniques: Vec<Technique> = Vec::new();
    for row in fields::tables(&table, "technique")? {
        let id = fields::string(row, "id")?;
        if !valid_id(&id) {
            return Err(format!("'{id}' is not an MITRE technique id"));
        }
        if techniques.iter().any(|t| t.id == id) {
            return Err(format!("the MITRE list names {id} twice"));
        }
        techniques.push(Technique {
            id,
            name: fields::string(row, "name")?,
        });
    }
    if techniques.is_empty() {
        return Err("the MITRE list names no techniques".into());
    }
    Ok((pin, techniques))
}

/// Whether an id has the MITRE form: `AML.T` then four digits, optionally `.` and three digits.
pub fn valid_id(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("AML.T") else {
        return false;
    };
    let (main, sub) = match rest.split_once('.') {
        Some((main, sub)) => (main, Some(sub)),
        None => (rest, None),
    };
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let sub_ok = match sub {
        None => true,
        Some(s) => digits(s, 3),
    };
    digits(main, 4) && sub_ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taxonomy::Taxonomy;

    #[test]
    fn the_vendored_list_is_the_pinned_release() {
        let (pin, techniques) = vendored().unwrap();
        assert_eq!(pin.version, "2026.12");
        assert_eq!(pin.commit, "779ecb9dfec0bf7f1642e64d6e68196a326c69c8");
        assert_eq!(pin.commit_date, "2026-12-23");
        assert_eq!(techniques.len(), 240);
        assert_eq!(techniques[0].id, "AML.T0000");
        assert!(techniques
            .iter()
            .any(|t| t.id == "AML.T0011.000" && t.name == "Unsafe AI Artifacts"));
    }

    #[test]
    fn every_mapped_id_is_a_pinned_technique() {
        let taxonomy = Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap();
        let (_, techniques) = vendored().unwrap();
        let mut checked = 0;
        for category in taxonomy.all() {
            for id in &category.mitre_techniques {
                assert!(
                    techniques.iter().any(|t| &t.id == id),
                    "{} maps to {id}, which is not in the pinned MITRE list",
                    category.id
                );
                checked += 1;
            }
        }
        assert!(checked > 0, "no category maps to MITRE at all");
    }

    #[test]
    fn ids_have_the_mitre_shape() {
        assert!(valid_id("AML.T0000"));
        assert!(valid_id("AML.T0011.000"));
        assert!(!valid_id("AML.T000"));
        assert!(!valid_id("AML.T00000"));
        assert!(!valid_id("AML.T0011.00"));
        assert!(!valid_id("AML.T0011.0000"));
        assert!(!valid_id("AML.X0011"));
        assert!(!valid_id("MT-EXEC-DESERIALISE"));
        assert!(!valid_id("AML.Tabcd"));
        assert!(!valid_id("AML.T0011.abc"));
    }

    #[test]
    fn a_list_with_a_bad_id_or_a_duplicate_is_refused() {
        let header = "schema = \"mitre-techniques/1\"\ncatalogue_version = \"1\"\ncommit = \"c\"\ncommit_date = \"2026-01-01\"\n";
        let good = format!("{header}[[technique]]\nid = \"AML.T0001\"\nname = \"One\"\n");
        assert!(parse(&good).is_ok());
        let bad = format!("{header}[[technique]]\nid = \"T1\"\nname = \"One\"\n");
        assert!(parse(&bad)
            .unwrap_err()
            .contains("not an MITRE technique id"));
        let twice = format!("{good}[[technique]]\nid = \"AML.T0001\"\nname = \"Again\"\n");
        assert!(parse(&twice).unwrap_err().contains("twice"));
    }

    #[test]
    fn a_list_with_the_wrong_schema_or_no_techniques_is_refused() {
        assert!(parse("schema = \"other/1\"\n")
            .unwrap_err()
            .contains("expected"));
        let empty = "schema = \"mitre-techniques/1\"\ncatalogue_version = \"1\"\ncommit = \"c\"\ncommit_date = \"2026-01-01\"\n";
        assert!(parse(empty).unwrap_err().contains("no techniques"));
    }

    #[test]
    fn a_list_that_is_not_toml_or_lacks_a_pin_is_refused() {
        assert!(parse("schema = ").unwrap_err().contains("not valid TOML"));
        let no_pin = "schema = \"mitre-techniques/1\"\n";
        assert!(parse(no_pin).unwrap_err().contains("'catalogue_version'"));
    }

    #[test]
    fn a_technique_without_a_name_is_refused() {
        let header = "schema = \"mitre-techniques/1\"\ncatalogue_version = \"1\"\ncommit = \"c\"\ncommit_date = \"2026-01-01\"\n";
        let no_name = format!("{header}[[technique]]\nid = \"AML.T0001\"\n");
        assert!(parse(&no_name).unwrap_err().contains("'name'"));
    }
}
