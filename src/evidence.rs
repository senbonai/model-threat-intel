//! The optional `[evidence]` table of a first party record: how one of our
//! scanners reached the finding, so anyone can repeat the check with an open tool.
//!
//! Evidence holds hashes, rule ids and observed facts. It has no field for a
//! payload, code or template text, and any key that is not in the list below
//! is refused by name. `parse` reads the types, `check` applies the rules.

use toml::{Table, Value};

use crate::fields;
use crate::indicators::hex;

/// The publisher a first party finding carries on every source (Q-966).
pub const FIRST_PARTY: &str = "Senbonzakura";

const FIELDS: [&str; 10] = [
    "scanner",
    "scanner_version",
    "rule_pack",
    "rules",
    "revision",
    "read",
    "observed",
    "second_reader",
    "scan_key",
    "ticket",
];
const RULE_PACK: [&str; 2] = ["version", "sha256"];
const READ: [&str; 4] = ["file", "sha256", "member", "member_sha256"];
const MAX_RULE: usize = 64;
const MAX_FACT: usize = 200;
const MAX_TICKET: usize = 64;

/// The signed rule pack the scanner ran, by version and digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulePack {
    pub version: i64,
    pub sha256: String,
}

/// One file the scanner read, and the member inside it when there is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Read {
    pub file: String,
    pub sha256: String,
    pub member: String,
    pub member_sha256: String,
}

/// The whole `[evidence]` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub scanner: String,
    pub scanner_version: String,
    pub rule_pack: RulePack,
    pub rules: Vec<String>,
    pub revision: String,
    pub read: Vec<Read>,
    pub observed: Vec<String>,
    pub second_reader: String,
    pub scan_key: String,
    /// The hand analysis ticket, required when a source names an analyst.
    pub ticket: Option<String>,
}

/// Reads the `[evidence]` table. Unknown fields are refused by name.
pub fn parse(table: &Table) -> Result<Evidence, String> {
    known(table, "evidence", &FIELDS)?;
    let rule_pack = match table.get("rule_pack") {
        Some(Value::Table(inner)) => {
            known(inner, "evidence.rule_pack", &RULE_PACK)?;
            RulePack {
                version: integer(inner, "version")?,
                sha256: fields::string(inner, "sha256")?,
            }
        }
        Some(_) => return Err("'evidence.rule_pack' must be a table".into()),
        None => return Err("field 'rule_pack' is missing from [evidence]".into()),
    };
    let read = fields::tables(table, "read")?
        .into_iter()
        .map(|t| {
            known(t, "evidence.read", &READ)?;
            Ok(Read {
                file: fields::string(t, "file")?,
                sha256: fields::string(t, "sha256")?,
                member: fields::optional_string(t, "member")?,
                member_sha256: fields::optional_string(t, "member_sha256")?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Evidence {
        scanner: fields::string(table, "scanner")?,
        scanner_version: fields::string(table, "scanner_version")?,
        rule_pack,
        rules: fields::strings(table, "rules")?,
        revision: fields::optional_string(table, "revision")?,
        read,
        observed: fields::strings(table, "observed")?,
        second_reader: fields::string(table, "second_reader")?,
        scan_key: fields::string(table, "scan_key")?,
        ticket: fields::text_if_present(table, "ticket")?,
    })
}

fn known(table: &Table, name: &str, allowed: &[&str]) -> Result<(), String> {
    match table.keys().find(|key| !allowed.contains(&key.as_str())) {
        None => Ok(()),
        Some(key) => Err(format!(
            "'{name}' has the field '{key}', which is not allowed; the allowed fields are {}",
            allowed.join(", ")
        )),
    }
}

fn integer(table: &Table, key: &str) -> Result<i64, String> {
    match table.get(key) {
        Some(Value::Integer(n)) => Ok(*n),
        Some(_) => Err(format!("field '{key}' must be a whole number")),
        None => Err(format!("field '{key}' is missing")),
    }
}

/// Applies the evidence rules. Each reason names the part that is wrong.
pub fn check(evidence: &Evidence, out: &mut Vec<String>) {
    if evidence.scanner.trim().is_empty() {
        out.push("evidence needs the scanner name".into());
    }
    if evidence.scanner_version.trim().is_empty() {
        out.push("evidence needs the scanner version".into());
    }
    if evidence.rule_pack.version < 1 {
        out.push(format!(
            "rule_pack version {} is not a version; it starts at 1",
            evidence.rule_pack.version
        ));
    }
    if let Err(reason) = hex(&evidence.rule_pack.sha256, 64) {
        out.push(format!("rule_pack sha256: {reason}"));
    }
    if evidence.rules.is_empty() {
        out.push("evidence lists no rules".into());
    }
    for rule in &evidence.rules {
        if !valid_rule(rule) {
            out.push(format!(
                "rule '{rule}' is not a rule id: 1 to {MAX_RULE} capitals, digits, hyphens or underscores"
            ));
        }
    }
    if let Err(reason) = hex(&evidence.revision, 40) {
        out.push(format!("evidence revision: {reason}"));
    }
    if evidence.read.is_empty() {
        out.push("evidence lists no file the scanner read".into());
    }
    for read in &evidence.read {
        if read.file.trim().is_empty() {
            out.push("every read needs a file name".into());
        }
        if let Err(reason) = hex(&read.sha256, 64) {
            out.push(format!("read {} sha256: {reason}", read.file));
        }
        if read.member.is_empty() {
            if !read.member_sha256.is_empty() {
                out.push(format!(
                    "read {} has a member_sha256 but no member",
                    read.file
                ));
            }
        } else if let Err(reason) = hex(&read.member_sha256, 64) {
            out.push(format!("read {} member_sha256: {reason}", read.file));
        }
    }
    if evidence.observed.is_empty() {
        out.push("evidence lists no observed fact".into());
    }
    for fact in &evidence.observed {
        let length = fact.chars().count();
        if fact.trim().is_empty() || length > MAX_FACT {
            out.push(format!(
                "every observed fact must have 1 to {MAX_FACT} characters; '{fact}' does not"
            ));
        }
    }
    if evidence.second_reader.trim().is_empty() {
        out.push("evidence needs a second reader, or the words 'not run'".into());
    }
    if let Err(reason) = hex(&evidence.scan_key, 64) {
        out.push(format!("scan_key: {reason}"));
    }
    if let Some(ticket) = &evidence.ticket {
        if !valid_ticket(ticket) {
            out.push(format!(
                "ticket '{ticket}' is not a ticket id: 1 to {MAX_TICKET} letters, digits, hyphens, underscores or dots, starting with a letter or digit"
            ));
        }
    }
}

fn valid_ticket(ticket: &str) -> bool {
    ticket.len() <= MAX_TICKET
        && ticket
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
        && ticket
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

fn valid_rule(rule: &str) -> bool {
    !rule.is_empty()
        && rule.len() <= MAX_RULE
        && rule
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A complete `[evidence]` table as a record header carries it.
    pub(crate) fn sample() -> String {
        format!(
            "[evidence]\nscanner = \"senbonzakura-guard/1\"\nscanner_version = \"workbench 1.0.0\"\nrule_pack = {{ version = 9, sha256 = \"{h}\" }}\nrules = [\"SZ-PICKLE-001\"]\nrevision = \"{r}\"\nread = [{{ file = \"pytorch_model.bin\", sha256 = \"{h}\", member = \"archive/data.pkl\", member_sha256 = \"{h}\" }}]\nobserved = [\"imports: builtins.exec\"]\nsecond_reader = \"not run\"\nscan_key = \"{h}\"\n",
            h = "1".repeat(64),
            r = "2".repeat(40),
        )
    }

    /// Parses the `[evidence]` table out of a sample that holds it at the top level.
    fn parsed(text: &str) -> Result<Evidence, String> {
        let root: Table = text.parse().unwrap();
        parse(root["evidence"].as_table().unwrap())
    }

    fn reasons(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        check(&parsed(text).unwrap(), &mut out);
        out
    }

    #[test]
    fn a_complete_table_parses_and_passes() {
        let text = sample();
        let found = parsed(&text).unwrap();
        assert_eq!(found.rule_pack.version, 9);
        assert_eq!(found.rules, vec!["SZ-PICKLE-001".to_string()]);
        assert_eq!(found.read[0].member, "archive/data.pkl");
        assert_eq!(found.observed.len(), 1);
        assert!(reasons(&text).is_empty());
    }

    #[test]
    fn a_read_without_a_member_is_clean() {
        let member = format!(
            ", member = \"archive/data.pkl\", member_sha256 = \"{}\"",
            "1".repeat(64)
        );
        let text = sample().replace(&member, "");
        let found = parsed(&text).unwrap();
        assert!(found.read[0].member.is_empty());
        assert!(reasons(&text).is_empty());
    }

    #[test]
    fn an_unknown_or_mistyped_field_is_refused_by_name() {
        let extra = sample().replace("second_reader", "payload = \"x\"\nsecond_reader");
        assert!(parsed(&extra).unwrap_err().contains("'payload'"));
        let typed = sample().replace("version = 9", "version = \"9\"");
        assert!(parsed(&typed).unwrap_err().contains("'version'"));
        let no_pack: String = sample()
            .lines()
            .filter(|line| !line.starts_with("rule_pack"))
            .map(|line| format!("{line}\n"))
            .collect();
        assert!(parsed(&no_pack)
            .unwrap_err()
            .contains("'rule_pack' is missing"));
        let no_version = sample().replace("version = 9, ", "");
        assert!(parsed(&no_version)
            .unwrap_err()
            .contains("'version' is missing"));
        let renamed = sample().replace("rule_pack = ", "other = ");
        assert!(parsed(&renamed).unwrap_err().contains("'other'"));
        let not_table = sample().replace("rule_pack = {", "rule_pack = 3 #{");
        assert!(parsed(&not_table).unwrap_err().contains("must be a table"));
        let pack_extra = sample().replace("version = 9,", "version = 9, note = \"x\",");
        assert!(parsed(&pack_extra)
            .unwrap_err()
            .contains("'evidence.rule_pack'"));
        let read_extra = sample().replace(
            "file = \"pytorch_model.bin\",",
            "file = \"pytorch_model.bin\", note = \"x\",",
        );
        assert!(parsed(&read_extra).unwrap_err().contains("'evidence.read'"));
        let read_not_table = sample().replace("read = [{", "read = [1, {");
        assert!(parsed(&read_not_table)
            .unwrap_err()
            .contains("must be a table"));
        let missing_scanner = sample().replace("scanner = \"senbonzakura-guard/1\"\n", "");
        assert!(parsed(&missing_scanner).unwrap_err().contains("'scanner'"));
    }

    #[test]
    fn every_bad_part_is_named_by_the_check() {
        let cases: [(&str, &str, &str); 14] = [
            (
                "scanner = \"senbonzakura-guard/1\"",
                "scanner = \" \"",
                "scanner name",
            ),
            (
                "scanner_version = \"workbench 1.0.0\"",
                "scanner_version = \"\"",
                "scanner version",
            ),
            ("version = 9", "version = 0", "is not a version"),
            (
                "rule_pack = { version = 9, sha256 = \"1111",
                "rule_pack = { version = 9, sha256 = \"11",
                "rule_pack sha256",
            ),
            (
                "rules = [\"SZ-PICKLE-001\"]",
                "rules = []",
                "lists no rules",
            ),
            (
                "rules = [\"SZ-PICKLE-001\"]",
                "rules = [\"sz lower\"]",
                "is not a rule id",
            ),
            ("revision = \"2222", "revision = \"22", "evidence revision"),
            ("read = [{", "read = [] #{", "lists no file"),
            (
                "file = \"pytorch_model.bin\", sha256 = \"1111",
                "file = \"pytorch_model.bin\", sha256 = \"11",
                "read pytorch_model.bin sha256",
            ),
            (
                "member_sha256 = \"1111",
                "member_sha256 = \"11",
                "member_sha256",
            ),
            (
                "file = \"pytorch_model.bin\"",
                "file = \" \"",
                "every read needs a file name",
            ),
            (
                "observed = [\"imports: builtins.exec\"]",
                "observed = []",
                "lists no observed fact",
            ),
            (
                "observed = [\"imports: builtins.exec\"]",
                "observed = [\"\"]",
                "every observed fact",
            ),
            (
                "second_reader = \"not run\"",
                "second_reader = \" \"",
                "second reader",
            ),
        ];
        for (from, to, part) in cases {
            let text = sample().replace(from, to);
            assert!(
                reasons(&text).iter().any(|r| r.contains(part)),
                "{part} not named for {to}"
            );
        }
        let scan_key = sample().replace("scan_key = \"1111", "scan_key = \"11");
        assert!(reasons(&scan_key).iter().any(|r| r.contains("scan_key")));
        let long = sample().replace("imports: builtins.exec", &"x".repeat(MAX_FACT + 1));
        assert!(reasons(&long)
            .iter()
            .any(|r| r.contains("every observed fact")));
    }

    #[test]
    fn a_member_hash_without_a_member_is_refused() {
        let text = sample().replace("member = \"archive/data.pkl\"", "member = \"\"");
        assert!(reasons(&text).iter().any(|r| r.contains("but no member")));
    }

    #[test]
    fn rule_ids_follow_the_rule_pack_shape() {
        assert!(valid_rule("SZ-PICKLE_001"));
        assert!(!valid_rule(""));
        assert!(!valid_rule("sz"));
        assert!(!valid_rule(&"A".repeat(MAX_RULE + 1)));
    }

    #[test]
    fn a_ticket_is_optional_and_read_as_text() {
        assert_eq!(parsed(&sample()).unwrap().ticket, None);
        let with = sample() + "ticket = \"HA-2026-0007\"\n";
        assert_eq!(
            parsed(&with).unwrap().ticket.as_deref(),
            Some("HA-2026-0007")
        );
        assert!(reasons(&with).is_empty());
        let number = sample() + "ticket = 7\n";
        assert!(parsed(&number).unwrap_err().contains("'ticket'"));
    }

    #[test]
    fn a_ticket_must_be_a_short_identifier() {
        for bad in [
            "",
            "-leading",
            "has space",
            "slash/inside",
            &"A".repeat(MAX_TICKET + 1),
        ] {
            let text = sample() + &format!("ticket = \"{bad}\"\n");
            assert!(
                reasons(&text)
                    .iter()
                    .any(|r| r.contains("is not a ticket id")),
                "{bad:?}"
            );
        }
        let longest = sample() + &format!("ticket = \"{}\"\n", "A".repeat(MAX_TICKET));
        assert!(reasons(&longest).is_empty());
    }

    #[test]
    fn valid_ticket_covers_its_branches() {
        assert!(valid_ticket("a.b_c-9"));
        assert!(!valid_ticket(""));
        assert!(!valid_ticket("a b"));
    }
}
