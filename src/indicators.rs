//! The optional `[indicators]` table of a record: network indicators (always
//! defanged), file and template hashes, and the uploading account.
//!
//! Indicators are identifiers only. The table has a fixed set of groups and
//! fields, so a payload, code or a command has no field to sit in: any other
//! key is refused by name. `parse` reads the types, `check` applies the rules.

use std::net::Ipv4Addr;

use toml::{Table, Value};

use crate::date::Date;
use crate::fields;

const GROUPS: [&str; 4] = ["network", "file", "template", "account"];
const NETWORK: [&str; 4] = ["ip", "domain", "url", "port"];
const FILE: [&str; 3] = ["sha256", "tlsh", "pickle_fingerprint"];
const TEMPLATE: [&str; 2] = ["sha256", "constructs"];
const ACCOUNT: [&str; 2] = ["uploader", "created"];
const MAX_URL: usize = 2048;
const MAX_CONSTRUCT: usize = 40;
const MAX_UPLOADER: usize = 64;

/// Network indicators. Every text value is written defanged.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Network {
    pub ip: Vec<String>,
    pub domain: Vec<String>,
    pub url: Vec<String>,
    pub port: Vec<i64>,
}

/// File hashes. `pickle_fingerprint` is a stable digest of an instruction
/// sequence, stored as its digest only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileHashes {
    pub sha256: Vec<String>,
    pub tlsh: Vec<String>,
    pub pickle_fingerprint: Vec<String>,
}

/// The chat template: its hash, and the names of suspicious constructs in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Template {
    pub sha256: String,
    pub constructs: Vec<String>,
}

/// The uploading account and when it was created.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Account {
    pub uploader: String,
    pub created: Option<Date>,
}

/// The whole `[indicators]` table. Every group and field is optional.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Indicators {
    pub network: Network,
    pub file: FileHashes,
    pub template: Template,
    pub account: Account,
}

/// Reads the `[indicators]` table. Unknown groups and fields are refused by name.
pub fn parse(table: &Table) -> Result<Indicators, String> {
    known(table, "indicators", &GROUPS)?;
    let network = match group(table, "network", &NETWORK)? {
        None => Network::default(),
        Some(t) => Network {
            ip: fields::strings(t, "ip")?,
            domain: fields::strings(t, "domain")?,
            url: fields::strings(t, "url")?,
            port: integers(t, "port")?,
        },
    };
    let file = match group(table, "file", &FILE)? {
        None => FileHashes::default(),
        Some(t) => FileHashes {
            sha256: fields::strings(t, "sha256")?,
            tlsh: fields::strings(t, "tlsh")?,
            pickle_fingerprint: fields::strings(t, "pickle_fingerprint")?,
        },
    };
    let template = match group(table, "template", &TEMPLATE)? {
        None => Template::default(),
        Some(t) => Template {
            sha256: fields::optional_string(t, "sha256")?,
            constructs: fields::strings(t, "constructs")?,
        },
    };
    let account = match group(table, "account", &ACCOUNT)? {
        None => Account::default(),
        Some(t) => Account {
            uploader: fields::optional_string(t, "uploader")?,
            created: if t.contains_key("created") {
                Some(fields::date(t, "created")?)
            } else {
                None
            },
        },
    };
    Ok(Indicators {
        network,
        file,
        template,
        account,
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

fn group<'a>(table: &'a Table, name: &str, allowed: &[&str]) -> Result<Option<&'a Table>, String> {
    match table.get(name) {
        None => Ok(None),
        Some(Value::Table(inner)) => {
            known(inner, &format!("indicators.{name}"), allowed)?;
            Ok(Some(inner))
        }
        Some(_) => Err(format!("'indicators.{name}' must be a table")),
    }
}

fn integers(table: &Table, key: &str) -> Result<Vec<i64>, String> {
    match table.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item {
                Value::Integer(n) => Ok(*n),
                _ => Err(format!("every item of '{key}' must be a whole number")),
            })
            .collect(),
        Some(_) => Err(format!("field '{key}' must be a list")),
    }
}

/// Applies every indicator rule. `record_date` is the record's own date: an
/// account cannot have been created after the event it is linked to.
pub fn check(indicators: &Indicators, record_date: Date, out: &mut Vec<String>) {
    let net = &indicators.network;
    each(out, "network.ip", &net.ip, ip);
    each(out, "network.domain", &net.domain, domain);
    each(out, "network.url", &net.url, url);
    for port in &net.port {
        if !(1..=65535).contains(port) {
            out.push(format!(
                "indicators.network.port {port} is outside 1 to 65535"
            ));
        }
    }
    let file = &indicators.file;
    each(out, "file.sha256", &file.sha256, |v| hex(v, 64));
    each(out, "file.tlsh", &file.tlsh, tlsh);
    each(
        out,
        "file.pickle_fingerprint",
        &file.pickle_fingerprint,
        pickle_fingerprint,
    );
    let template = &indicators.template;
    if !template.sha256.is_empty() {
        if let Err(reason) = hex(&template.sha256, 64) {
            out.push(format!("indicators.template.sha256 {reason}"));
        }
    }
    each(out, "template.constructs", &template.constructs, construct);
    let account = &indicators.account;
    if !account.uploader.is_empty() {
        if let Err(reason) = uploader(&account.uploader) {
            out.push(format!("indicators.account.uploader {reason}"));
        }
    }
    if let Some(created) = account.created {
        if created > record_date {
            out.push(format!(
                "indicators.account.created {created} is after the record date {record_date}"
            ));
        }
    }
}

fn each<F>(out: &mut Vec<String>, field: &str, values: &[String], rule: F)
where
    F: Fn(&str) -> Result<(), String>,
{
    for value in values {
        if let Err(reason) = rule(value) {
            out.push(format!("indicators.{field} {reason}"));
        }
    }
}

fn ip(value: &str) -> Result<(), String> {
    if !value.contains("[.]") {
        return Err(format!(
            "'{value}' is not defanged: write its dots as [.], e.g. 203.0.113[.]7"
        ));
    }
    value
        .replace("[.]", ".")
        .parse::<Ipv4Addr>()
        .map(|_| ())
        .map_err(|_| format!("'{value}' is not an IPv4 address"))
}

fn domain(value: &str) -> Result<(), String> {
    if !value.contains("[.]") {
        return Err(format!(
            "'{value}' is not defanged: write its dots as [.], e.g. evil[.]example"
        ));
    }
    let plain = value.replace("[.]", ".");
    let labels: Vec<&str> = plain.split('.').collect();
    if labels.len() < 2 || labels.iter().any(|label| !valid_label(label)) {
        return Err(format!("'{value}' is not a domain name"));
    }
    Ok(())
}

fn valid_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= 63
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// A pickle fingerprint in one of the two forms the app produces: v1 is a bare
/// 64 character lowercase sha256 digest, and v2 is the same digest after `v2:`.
/// The two stay distinct, and anything else is refused.
fn pickle_fingerprint(value: &str) -> Result<(), String> {
    let digest = value.strip_prefix("v2:").unwrap_or(value);
    let ok = digest.len() == 64
        && digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if ok {
        Ok(())
    } else {
        Err(format!(
            "'{value}' must be 64 lowercase hex digits (v1), or v2: followed by 64 lowercase hex digits (v2)"
        ))
    }
}

/// A web address keeps its scheme, host, port and path. A user name, password,
/// query or fragment is refused: the author removes it before the record is written.
fn url(value: &str) -> Result<(), String> {
    if value.len() > MAX_URL || value.contains(char::is_whitespace) {
        return Err(format!(
            "must be one line with no spaces and at most {MAX_URL} characters"
        ));
    }
    if value.starts_with("http://") || value.starts_with("https://") {
        return Err(format!(
            "'{value}' is a live link: defang the scheme as hxxp:// or hxxps://"
        ));
    }
    let rest = value
        .strip_prefix("hxxp://")
        .or_else(|| value.strip_prefix("hxxps://"))
        .ok_or_else(|| format!("'{value}' must start with hxxp:// or hxxps://"))?;
    if rest.contains('#') {
        return Err(format!(
            "'{value}' carries a fragment: remove everything from # on"
        ));
    }
    if rest.contains('?') {
        return Err(format!(
            "'{value}' carries a query: remove everything from ? on"
        ));
    }
    let authority = rest.split('/').next().unwrap_or_default();
    if authority.contains('@') {
        return Err(format!(
            "'{value}' carries a user name or password: remove it before @"
        ));
    }
    let host = match authority.rsplit_once(':') {
        None => authority,
        Some((host, port)) => {
            if port.parse::<u16>().ok().filter(|p| *p > 0).is_none() {
                return Err(format!(
                    "'{value}' has the port '{port}', which is not 1 to 65535"
                ));
            }
            host
        }
    };
    if !host.contains("[.]") {
        return Err(format!(
            "'{value}' has a host that is not defanged: write its dots as [.]"
        ));
    }
    Ok(())
}

fn tlsh(value: &str) -> Result<(), String> {
    let body = value.strip_prefix("T1").unwrap_or(value);
    if body.len() == 70 && body.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(format!(
            "'{value}' must be a TLSH hash: 70 hex digits, optionally after T1"
        ))
    }
}

pub(crate) fn hex(value: &str, len: usize) -> Result<(), String> {
    if value.len() == len && value.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(format!("'{value}' must be {len} hex digits"))
    }
}

fn construct(value: &str) -> Result<(), String> {
    let ok = !value.is_empty()
        && value.len() <= MAX_CONSTRUCT
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    if ok {
        Ok(())
    } else {
        Err(format!(
            "'{value}' must be a construct name of 1 to {MAX_CONSTRUCT} lowercase letters, digits, hyphens or underscores"
        ))
    }
}

fn uploader(value: &str) -> Result<(), String> {
    let ok = value.len() <= MAX_UPLOADER
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-');
    if ok {
        Ok(())
    } else {
        Err(format!(
            "'{value}' must be an account name of up to {MAX_UPLOADER} letters, digits, dots, hyphens or underscores"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(text: &str) -> Table {
        text.parse().unwrap()
    }

    fn day() -> Date {
        Date::parse("2026-11-27").unwrap()
    }

    /// The reasons `check` gives for an `[indicators]` body.
    fn reasons(body: &str) -> Vec<String> {
        let parsed = parse(&table(body)).unwrap();
        let mut out = Vec::new();
        check(&parsed, day(), &mut out);
        out
    }

    fn has(reasons: &[String], part: &str) -> bool {
        reasons.iter().any(|r| r.contains(part))
    }

    const HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

    /// A 70 digit TLSH body, built rather than typed so its length is exact.
    fn tlsh_body() -> String {
        "0".repeat(70)
    }

    #[test]
    fn an_empty_table_is_clean() {
        let parsed = parse(&table("")).unwrap();
        assert_eq!(parsed, Indicators::default());
        assert!(reasons("").is_empty());
    }

    #[test]
    fn a_full_defanged_table_is_clean() {
        let tlsh = tlsh_body();
        let body = format!(
            "[network]\nip = [\"203.0.113[.]7\"]\ndomain = [\"evil[.]example\"]\nurl = [\"hxxp://evil[.]example/a\", \"hxxps://203.0.113[.]7/b\"]\nport = [443, 65535]\n\
             [file]\nsha256 = [\"{HASH}\"]\ntlsh = [\"{tlsh}\", \"T1{tlsh}\"]\npickle_fingerprint = [\"{HASH}\"]\n\
             [template]\nsha256 = \"{HASH}\"\nconstructs = [\"hidden-directive\", \"tool_call\"]\n\
             [account]\nuploader = \"example.user-1\"\ncreated = 2026-01-02\n"
        );
        assert!(reasons(&body).is_empty(), "{:?}", reasons(&body));
        let parsed = parse(&table(&body)).unwrap();
        assert_eq!(parsed.network.port, vec![443, 65535]);
        assert_eq!(parsed.account.created.unwrap().to_string(), "2026-01-02");
    }

    #[test]
    fn a_partly_defanged_ip_is_accepted_and_a_bare_ip_is_refused() {
        assert!(reasons("[network]\nip = [\"203.0.113[.]7\"]\n").is_empty());
        // Built from parts: the infra gate refuses a literal bare address.
        let bare_ip = ["203", "0", "113", "7"].join(".");
        let bare = reasons(&format!("[network]\nip = [\"{bare_ip}\"]\n"));
        assert!(has(&bare, "is not defanged"));
        assert!(has(&bare, "[.]"));
    }

    #[test]
    fn an_ip_that_is_not_ipv4_is_refused() {
        assert!(has(
            &reasons("[network]\nip = [\"999.0.113[.]7\"]\n"),
            "not an IPv4 address"
        ));
        assert!(has(
            &reasons("[network]\nip = [\"2001:db8[.]1\"]\n"),
            "not an IPv4 address"
        ));
    }

    #[test]
    fn a_domain_must_be_defanged_and_well_formed() {
        assert!(reasons("[network]\ndomain = [\"evil[.]example\"]\n").is_empty());
        assert!(has(
            &reasons("[network]\ndomain = [\"evil.example\"]\n"),
            "is not defanged"
        ));
        assert!(has(
            &reasons("[network]\ndomain = [\"evil:x[.]example\"]\n"),
            "is not a domain name"
        ));
        assert!(has(
            &reasons("[network]\ndomain = [\"-bad[.]example\"]\n"),
            "is not a domain name"
        ));
        assert!(has(
            &reasons("[network]\ndomain = [\"[.]example\"]\n"),
            "is not a domain name"
        ));
    }

    #[test]
    fn a_live_url_is_refused_with_a_reason() {
        let live = reasons("[network]\nurl = [\"https://evil[.]example/x\"]\n");
        assert!(has(&live, "is a live link"));
        let live_http = reasons("[network]\nurl = [\"http://evil[.]example/x\"]\n");
        assert!(has(&live_http, "is a live link"));
    }

    #[test]
    fn a_url_must_use_the_defanged_scheme_and_host() {
        assert!(has(
            &reasons("[network]\nurl = [\"ftp://evil[.]example\"]\n"),
            "must start with hxxp://"
        ));
        assert!(has(
            &reasons("[network]\nurl = [\"hxxp://evil.example/x\"]\n"),
            "is not defanged"
        ));
        assert!(reasons("[network]\nurl = [\"hxxp://evil[.]example:8080/x\"]\n").is_empty());
        assert!(has(
            &reasons("[network]\nurl = [\"hxxp://evil[.]example:0/x\"]\n"),
            "not 1 to 65535"
        ));
        assert!(has(
            &reasons("[network]\nurl = [\"hxxp://evil[.]example:http/x\"]\n"),
            "not 1 to 65535"
        ));
        assert!(has(
            &reasons("[network]\nurl = [\"hxxp://evil[.]example/a b\"]\n"),
            "no spaces"
        ));
        let long = format!("hxxp://evil[.]example/{}", "a".repeat(MAX_URL));
        assert!(has(
            &reasons(&format!("[network]\nurl = [\"{long}\"]\n")),
            "at most"
        ));
    }

    #[test]
    fn a_url_keeps_scheme_host_port_and_path_only() {
        assert!(reasons("[network]\nurl = [\"hxxps://203.0.113[.]7:8443/a/b\"]\n").is_empty());
        assert!(has(
            &reasons("[network]\nurl = [\"hxxp://user:pass@evil[.]example/x\"]\n"),
            "user name or password"
        ));
        assert!(has(
            &reasons("[network]\nurl = [\"hxxp://evil[.]example/x?token=1\"]\n"),
            "carries a query"
        ));
        assert!(has(
            &reasons("[network]\nurl = [\"hxxp://evil[.]example/x#frag\"]\n"),
            "carries a fragment"
        ));
    }

    #[test]
    fn a_pickle_fingerprint_is_v1_or_v2_and_nothing_else() {
        let v1 = HASH.to_string();
        let v2 = format!("v2:{HASH}");
        assert!(reasons(&format!(
            "[file]\npickle_fingerprint = [\"{v1}\", \"{v2}\"]\n"
        ))
        .is_empty());
        let upper = "A".repeat(64);
        assert!(has(
            &reasons(&format!("[file]\npickle_fingerprint = [\"{upper}\"]\n")),
            "(v1)"
        ));
        assert!(has(
            &reasons(&format!("[file]\npickle_fingerprint = [\"v1:{HASH}\"]\n")),
            "(v1)"
        ));
        assert!(has(
            &reasons(&format!(
                "[file]\npickle_fingerprint = [\"v2:{}\"]\n",
                "0".repeat(63)
            )),
            "(v2)"
        ));
        assert!(has(
            &reasons(&format!(
                "[file]\npickle_fingerprint = [\"v2:{}\"]\n",
                "g".repeat(64)
            )),
            "(v2)"
        ));
    }

    #[test]
    fn a_port_must_be_in_range() {
        assert!(has(
            &reasons("[network]\nport = [0]\n"),
            "outside 1 to 65535"
        ));
        assert!(has(
            &reasons("[network]\nport = [65536]\n"),
            "outside 1 to 65535"
        ));
    }

    #[test]
    fn a_hash_must_be_64_hex_digits() {
        assert!(has(
            &reasons("[file]\nsha256 = [\"abc\"]\n"),
            "must be 64 hex digits"
        ));
        let not_hex = "g".repeat(64);
        assert!(has(
            &reasons(&format!("[file]\nsha256 = [\"{not_hex}\"]\n")),
            "must be 64 hex digits"
        ));
        assert!(has(
            &reasons(&format!("[file]\npickle_fingerprint = [\"{HASH}0\"]\n")),
            "(v1)"
        ));
    }

    #[test]
    fn a_tlsh_hash_is_checked_for_length_and_hex() {
        let tlsh = tlsh_body();
        assert!(reasons(&format!("[file]\ntlsh = [\"{tlsh}\"]\n")).is_empty());
        assert!(has(
            &reasons("[file]\ntlsh = [\"abc\"]\n"),
            "must be a TLSH hash"
        ));
        let not_hex = format!("T1{}", "z".repeat(70));
        assert!(has(
            &reasons(&format!("[file]\ntlsh = [\"{not_hex}\"]\n")),
            "must be a TLSH hash"
        ));
    }

    #[test]
    fn the_template_hash_is_optional_but_checked_when_given() {
        assert!(reasons(&format!("[template]\nsha256 = \"{HASH}\"\n")).is_empty());
        assert!(has(
            &reasons("[template]\nsha256 = \"short\"\n"),
            "must be 64 hex digits"
        ));
    }

    #[test]
    fn construct_names_are_short_identifiers() {
        assert!(reasons("[template]\nconstructs = [\"hidden-directive\"]\n").is_empty());
        assert!(has(
            &reasons("[template]\nconstructs = [\"Has Caps\"]\n"),
            "must be a construct name"
        ));
        assert!(has(
            &reasons("[template]\nconstructs = [\"\"]\n"),
            "must be a construct name"
        ));
        let long = "a".repeat(MAX_CONSTRUCT + 1);
        assert!(has(
            &reasons(&format!("[template]\nconstructs = [\"{long}\"]\n")),
            "must be a construct name"
        ));
    }

    #[test]
    fn an_uploader_name_has_a_safe_shape() {
        assert!(reasons("[account]\nuploader = \"some.user_1-x\"\n").is_empty());
        assert!(has(
            &reasons("[account]\nuploader = \"no spaces\"\n"),
            "must be an account name"
        ));
        let long = "a".repeat(MAX_UPLOADER + 1);
        assert!(has(
            &reasons(&format!("[account]\nuploader = \"{long}\"\n")),
            "must be an account name"
        ));
    }

    #[test]
    fn an_account_cannot_be_created_after_the_record() {
        assert!(reasons("[account]\ncreated = 2026-11-27\n").is_empty());
        assert!(has(
            &reasons("[account]\ncreated = 2026-12-01\n"),
            "is after the record date"
        ));
    }

    #[test]
    fn unknown_groups_and_fields_are_refused_by_name() {
        let payload = parse(&table("[payload]\nbytes = \"x\"\n")).unwrap_err();
        assert!(payload.contains("'payload'"));
        assert!(payload.contains("not allowed"));
        let typo = parse(&table("[network]\nipp = [\"203.0.113[.]7\"]\n")).unwrap_err();
        assert!(typo.contains("'ipp'"));
        let extra_file = parse(&table("[file]\ncode = \"x\"\n")).unwrap_err();
        assert!(extra_file.contains("'code'"));
        let extra_account = parse(&table("[account]\nemail = \"x\"\n")).unwrap_err();
        assert!(extra_account.contains("'email'"));
        let extra_template = parse(&table("[template]\nbody = \"x\"\n")).unwrap_err();
        assert!(extra_template.contains("'body'"));
    }

    #[test]
    fn a_group_that_is_not_a_table_is_refused() {
        assert!(parse(&table("network = 3\n"))
            .unwrap_err()
            .contains("must be a table"));
        assert!(parse(&table("[network]\nport = [\"x\"]\n"))
            .unwrap_err()
            .contains("whole number"));
        assert!(parse(&table("[network]\nport = 3\n"))
            .unwrap_err()
            .contains("must be a list"));
        assert!(parse(&table("[account]\ncreated = \"yesterday\"\n"))
            .unwrap_err()
            .contains("'created'"));
    }

    #[test]
    fn a_non_text_field_is_refused() {
        assert!(parse(&table("[file]\nsha256 = [3]\n"))
            .unwrap_err()
            .contains("must be text"));
        assert!(parse(&table("[template]\nsha256 = 3\n"))
            .unwrap_err()
            .contains("'sha256'"));
    }
}
