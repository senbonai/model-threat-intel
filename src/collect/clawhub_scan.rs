//! ClawHub's own scan verdicts for skills (`clawhub-scan`). One request per skill to its scan route.
//! A verdict that flags the skill (malware blocked, suspicious, or a status other than clean) is a lead,
//! labelled as ClawHub's verdict and graded C; it never becomes an archive record or our finding. A
//! clean verdict is a refusal with its reason. Scanner names the adapter does not know are drift, so a
//! new scanner stops the source instead of being read as clean.

use serde::Deserialize;
use serde_json::Value;
use std::path::Path;

use super::fetch::Fetch;
use super::source::{self, run_source, Contract, Drift, Outcome, Unit};
use super::{Skips, SourceRun};
use crate::date::Date;

/// The scanner keys this adapter reads inside a verdict.
pub const KNOWN_SCANNERS: [&str; 2] = ["llm", "skillspector"];
/// The statuses this adapter reads: exactly the `SecuritySnapshot.status` enum of ClawHub's published
/// OpenAPI document. `pending` and `error` carry no verdict. A status outside this set is drift.
pub const KNOWN_STATUSES: [&str; 5] = ["clean", "suspicious", "malicious", "pending", "error"];

const CONTRACT: Contract = Contract {
    shape: "a JSON object with moderation flags, a security block with a status and known scanner keys, and a version",
};

/// Collects ClawHub's verdicts for the given skill slugs. A slug that fails is recorded and the others still run.
pub fn collect(fetch: &dyn Fetch, slugs: &[String], since: Date) -> SourceRun {
    run_source(
        &ClawhubScan {
            slugs: slugs.to_vec(),
        },
        fetch,
        since,
    )
}

/// The schema of the slug file the closed threatwatch writes. Any other schema is refused.
pub const SLUG_FILE_SCHEMA: u32 = 1;
/// The only source a slug file may name: the closed threatwatch's ClawHub skill listing.
pub const SLUG_FILE_SOURCE: &str = "clawhub-skills";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SlugFile {
    schema: u32,
    source: String,
    slugs: Vec<String>,
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// Reads the slugs the closed threatwatch wrote. A missing file, a file that is not in the expected
/// form, another schema or source, or a slug that is not a plain name is an error naming the file.
pub fn read_slug_file(path: &Path) -> Result<Vec<String>, String> {
    let shown = path.display();
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("could not read the ClawHub slug file {shown}: {e}"))?;
    let file: SlugFile = serde_json::from_str(&text)
        .map_err(|e| format!("the ClawHub slug file {shown} is not in the expected form: {e}"))?;
    if file.schema != SLUG_FILE_SCHEMA {
        return Err(format!(
            "the ClawHub slug file {shown} has schema {}; only {SLUG_FILE_SCHEMA} is read",
            file.schema
        ));
    }
    if file.source != SLUG_FILE_SOURCE {
        return Err(format!(
            "the ClawHub slug file {shown} names source {:?}; only {SLUG_FILE_SOURCE:?} is read",
            file.source
        ));
    }
    if let Some(bad) = file.slugs.iter().find(|slug| !valid_slug(slug)) {
        return Err(format!(
            "the ClawHub slug file {shown} names {bad:?}, which is not a skill slug"
        ));
    }
    Ok(file.slugs)
}

/// The ClawHub scan adapter over a list of slugs.
pub struct ClawhubScan {
    pub slugs: Vec<String>,
}

/// One checked verdict: the slug it was asked for, and the fields the lead needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub slug: String,
    pub version: String,
    pub status: String,
    pub malware_blocked: bool,
    pub suspicious: bool,
    pub severity: Option<String>,
}

/// The path segment for a slug: unreserved characters stay, everything else is percent encoded.
fn path_segment(slug: &str) -> String {
    let mut out = String::with_capacity(slug.len());
    for byte in slug.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

fn text<'a>(value: &'a Value, path: &str, field: &str) -> Result<&'a str, Drift> {
    value
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| Drift {
            field: field.to_string(),
            reason: format!("the verdict has no {field} text under {path}"),
        })
}

fn flag(value: &Value, field: &str) -> Result<bool, Drift> {
    value
        .get(field)
        .and_then(Value::as_bool)
        .ok_or_else(|| Drift {
            field: field.to_string(),
            reason: format!("the verdict has no true or false {field} flag"),
        })
}

impl source::Source for ClawhubScan {
    type Raw = (String, Value);
    type Typed = Verdict;
    type Key = String;

    fn id(&self) -> &'static str {
        "clawhub-scan"
    }

    fn name(&self) -> &'static str {
        "ClawHub scan verdicts"
    }

    fn contract(&self) -> &Contract {
        &CONTRACT
    }

    fn units(&self) -> Vec<Unit<String>> {
        self.slugs
            .iter()
            .map(|slug| Unit {
                key: slug.clone(),
                label: format!("ClawHub scan of {slug}"),
                url: format!(
                    "https://clawhub.ai/api/v1/skills/{}/scan",
                    path_segment(slug)
                ),
                headers: Vec::new(),
                post: None,
            })
            .collect()
    }

    fn split(&self, unit: &Unit<String>, body: &str) -> Result<Vec<Self::Raw>, Drift> {
        let value: Value = serde_json::from_str(body).map_err(|e| {
            Drift::new(&e, format!("the verdict is not in the expected form ({e})"))
        })?;
        Ok(vec![(unit.key.clone(), value)])
    }

    fn parse(&self, raw: &Self::Raw) -> Result<Self::Typed, Drift> {
        let (slug, value) = raw;
        let moderation = value.get("moderation").ok_or_else(|| Drift {
            field: "moderation".into(),
            reason: "the verdict has no moderation block".into(),
        })?;
        let security = value.get("security").ok_or_else(|| Drift {
            field: "security".into(),
            reason: "the verdict has no security block".into(),
        })?;
        let version = value
            .get("version")
            .and_then(|v| v.get("version"))
            .and_then(Value::as_str)
            .ok_or_else(|| Drift {
                field: "version".into(),
                reason: "the verdict has no version text".into(),
            })?;
        let status = text(security, "security", "status")?;
        if !KNOWN_STATUSES.contains(&status) {
            return Err(Drift {
                field: "status".into(),
                reason: format!("the verdict status {status:?} is not one this adapter reads"),
            });
        }
        let scanners = security
            .get("scanners")
            .and_then(Value::as_object)
            .ok_or_else(|| Drift {
                field: "scanners".into(),
                reason: "the verdict has no scanners block".into(),
            })?;
        for key in scanners.keys() {
            if !KNOWN_SCANNERS.contains(&key.as_str()) {
                return Err(Drift {
                    field: key.clone(),
                    reason: format!(
                        "the verdict names a scanner {key:?} this adapter does not read"
                    ),
                });
            }
        }
        let severity = scanners
            .get("skillspector")
            .and_then(|s| s.get("severity"))
            .and_then(Value::as_str)
            .map(str::to_string);
        // The schema allows a null moderation block, which carries no action: both flags are false.
        let (malware_blocked, suspicious) = if moderation.is_null() {
            (false, false)
        } else {
            (
                flag(moderation, "isMalwareBlocked")?,
                flag(moderation, "isSuspicious")?,
            )
        };
        Ok(Verdict {
            slug: slug.clone(),
            version: version.to_string(),
            status: status.to_string(),
            malware_blocked,
            suspicious,
            severity,
        })
    }

    fn normalise(&self, item: &Verdict, _since: Date) -> Result<Outcome, &'static str> {
        match item.status.as_str() {
            "pending" => return Err(Skips::NOT_YET_SCANNED),
            "error" => return Err(Skips::SCAN_FAILED),
            _ => {}
        }
        if item.status == "clean" && !item.malware_blocked && !item.suspicious {
            return Err(Skips::CLEAN_VERDICT);
        }
        let severity = item.severity.as_deref().unwrap_or("none given");
        Ok(Outcome::Lead(format!(
            "ClawHub's verdict on {} {}: status {}, malware blocked {}, suspicious {}, severity {severity}. Outside verdict, graded C, not our finding.",
            item.slug,
            item.version,
            item.status,
            yes_no(item.malware_blocked),
            yes_no(item.suspicious),
        )))
    }
}

fn yes_no(flag: bool) -> &'static str {
    if flag {
        "yes"
    } else {
        "no"
    }
}

#[cfg(test)]
mod tests {
    use super::super::fetch::canned::Canned;
    use super::*;

    const RECORDED: &str = include_str!("../../tests/fixtures/collect/clawhub-scan.json");

    fn since() -> Date {
        Date::parse("2000-01-01").unwrap()
    }

    fn fetch_with(body: &str) -> Canned {
        Canned::new(vec![("https://clawhub.ai/api/v1/skills/", 200, body)])
    }

    fn verdict_json(status: &str, blocked: bool) -> String {
        format!(
            r#"{{"moderation":{{"isMalwareBlocked":{blocked},"isSuspicious":false}},"security":{{"status":"{status}","scanners":{{"llm":{{"verdict":"{status}"}}}}}},"version":{{"version":"1.0.0"}}}}"#
        )
    }

    #[test]
    fn the_recorded_suspicious_verdict_is_a_lead_labelled_as_clawhubs() {
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["open-claw-cash".into()],
            },
            &fetch_with(RECORDED),
            since(),
        );
        assert!(run.quarantine.is_none(), "{:?}", run.quarantine);
        assert_eq!(run.found.len(), 0);
        assert_eq!(run.leads.len(), 1);
        assert!(run.leads[0].contains("ClawHub's verdict on open-claw-cash 1.31.4"));
        assert!(run.leads[0].contains("status suspicious"));
        assert!(run.leads[0].contains("severity CRITICAL"));
        assert!(run.leads[0].contains("Outside verdict, graded C"));
    }

    #[test]
    fn a_clean_verdict_is_refused_with_its_reason() {
        let body = verdict_json("clean", false);
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["s".into()],
            },
            &fetch_with(&body),
            since(),
        );
        assert!(run.leads.is_empty());
        assert_eq!(run.skips.counts.get(Skips::CLEAN_VERDICT), Some(&1));
    }

    #[test]
    fn a_blocked_clean_status_still_leads() {
        let body = verdict_json("clean", true);
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["s".into()],
            },
            &fetch_with(&body),
            since(),
        );
        assert_eq!(run.leads.len(), 1);
        assert!(run.leads[0].contains("malware blocked yes"));
    }

    #[test]
    fn an_unknown_scanner_key_is_drift_not_a_crash() {
        let body = r#"{"moderation":{"isMalwareBlocked":false,"isSuspicious":false},"security":{"status":"clean","scanners":{"llm":{},"newthing":{}}},"version":{"version":"1"}}"#;
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["s".into()],
            },
            &fetch_with(body),
            since(),
        );
        let q = run
            .quarantine
            .expect("drift quarantines a source with one bad item");
        assert_eq!(q.field, "newthing");
        assert!(q.reason.contains("does not read"));
    }

    #[test]
    fn a_status_outside_the_known_set_is_drift() {
        let body = verdict_json("pending-review", false);
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["s".into()],
            },
            &fetch_with(&body),
            since(),
        );
        assert_eq!(run.quarantine.unwrap().field, "status");
    }

    #[test]
    fn every_missing_block_or_flag_is_named_as_drift() {
        let cases = [
            (
                r#"{"security":{"status":"clean","scanners":{}},"version":{"version":"1"}}"#,
                "moderation",
            ),
            (
                r#"{"moderation":{"isMalwareBlocked":false,"isSuspicious":false},"version":{"version":"1"}}"#,
                "security",
            ),
            (
                r#"{"moderation":{"isMalwareBlocked":false,"isSuspicious":false},"security":{"status":"clean","scanners":{}}}"#,
                "version",
            ),
            (
                r#"{"moderation":{"isMalwareBlocked":false,"isSuspicious":false},"security":{"scanners":{}},"version":{"version":"1"}}"#,
                "status",
            ),
            (
                r#"{"moderation":{"isMalwareBlocked":false,"isSuspicious":false},"security":{"status":"clean"},"version":{"version":"1"}}"#,
                "scanners",
            ),
            (
                r#"{"moderation":{"isSuspicious":false},"security":{"status":"clean","scanners":{}},"version":{"version":"1"}}"#,
                "isMalwareBlocked",
            ),
            (
                r#"{"moderation":{"isMalwareBlocked":false},"security":{"status":"clean","scanners":{}},"version":{"version":"1"}}"#,
                "isSuspicious",
            ),
        ];
        for (body, field) in cases {
            let run = run_source(
                &ClawhubScan {
                    slugs: vec!["s".into()],
                },
                &fetch_with(body),
                since(),
            );
            let q = run
                .quarantine
                .unwrap_or_else(|| panic!("{field} was accepted"));
            assert_eq!(q.field, field, "{body}");
        }
    }

    #[test]
    fn an_answer_that_is_not_json_quarantines_the_source() {
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["s".into()],
            },
            &fetch_with("<html>"),
            since(),
        );
        assert!(run.quarantine.is_some());
    }

    #[test]
    fn a_failing_slug_is_named_and_the_others_still_run() {
        let fetch = Canned::new(vec![
            ("https://clawhub.ai/api/v1/skills/bad/", 500, "oops"),
            ("https://clawhub.ai/api/v1/skills/good/", 200, RECORDED),
        ]);
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["bad".into(), "good".into()],
            },
            &fetch,
            since(),
        );
        assert_eq!(run.errors.len(), 1);
        assert!(run.errors[0].contains("ClawHub scan of bad"));
        assert!(run.errors[0].contains("HTTP 500"));
        assert_eq!(run.leads.len(), 1);
    }

    #[test]
    fn a_rate_limited_slug_is_recorded_without_its_verdict() {
        let fetch = Canned::new(vec![("https://clawhub.ai/api/v1/skills/", 429, "")]);
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["s".into()],
            },
            &fetch,
            since(),
        );
        assert_eq!(run.errors.len(), 1);
        assert!(run.errors[0].contains("HTTP 429"));
        assert!(run.leads.is_empty());
    }

    #[test]
    fn a_transport_failure_is_recorded() {
        let fetch =
            Canned::new(vec![]).with_error(Canned::failing("https://clawhub.ai/", "no route"));
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["s".into()],
            },
            &fetch,
            since(),
        );
        assert!(run.errors[0].contains("no route"));
    }

    #[test]
    fn a_slug_is_percent_encoded_in_its_address() {
        let adapter = ClawhubScan {
            slugs: vec!["a b/c".into()],
        };
        let units = source::Source::units(&adapter);
        assert_eq!(
            units[0].url,
            "https://clawhub.ai/api/v1/skills/a%20b%2Fc/scan"
        );
        assert_eq!(path_segment("ok-_.~9"), "ok-_.~9");
    }

    #[test]
    fn collect_runs_the_list_through_the_adapter() {
        let run = collect(
            &fetch_with(RECORDED),
            &["open-claw-cash".to_string()],
            since(),
        );
        assert_eq!(run.leads.len(), 1);
        assert_eq!(run.name, "ClawHub scan verdicts");
    }

    #[test]
    fn the_status_set_is_exactly_the_published_enum() {
        assert_eq!(
            KNOWN_STATUSES,
            ["clean", "suspicious", "malicious", "pending", "error"]
        );
    }

    #[test]
    fn a_pending_or_failed_scan_is_a_skip_with_its_reason_not_a_lead() {
        let pending = verdict_json("pending", false);
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["s".into()],
            },
            &fetch_with(&pending),
            since(),
        );
        assert!(run.leads.is_empty());
        assert_eq!(run.skips.counts.get(Skips::NOT_YET_SCANNED), Some(&1));

        let failed = verdict_json("error", false);
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["s".into()],
            },
            &fetch_with(&failed),
            since(),
        );
        assert!(run.leads.is_empty());
        assert_eq!(run.skips.counts.get(Skips::SCAN_FAILED), Some(&1));
    }

    #[test]
    fn a_null_moderation_block_carries_no_flags_and_a_clean_scan_is_refused() {
        let body = r#"{"moderation":null,"security":{"status":"clean","scanners":{}},"version":{"version":"1"}}"#;
        let run = run_source(
            &ClawhubScan {
                slugs: vec!["s".into()],
            },
            &fetch_with(body),
            since(),
        );
        assert!(run.quarantine.is_none());
        assert_eq!(run.skips.counts.get(Skips::CLEAN_VERDICT), Some(&1));
    }

    fn temp_file(name: &str, text: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "mti-clawhub-slugs-{}-{name}.json",
            std::process::id()
        ));
        std::fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn the_slug_file_yields_its_slugs_in_order() {
        let path = temp_file(
            "good",
            r#"{"schema":1,"source":"clawhub-skills","slugs":["buy-travel-esim","ori.dignity_gate"]}"#,
        );
        assert_eq!(
            read_slug_file(&path).unwrap(),
            vec![
                "buy-travel-esim".to_string(),
                "ori.dignity_gate".to_string()
            ]
        );
        let empty = temp_file(
            "empty",
            r#"{"schema":1,"source":"clawhub-skills","slugs":[]}"#,
        );
        assert!(read_slug_file(&empty).unwrap().is_empty());
    }

    #[test]
    fn a_missing_slug_file_is_an_error_that_names_the_path() {
        let path = std::env::temp_dir().join("mti-clawhub-slugs-no-such-file.json");
        let reason = read_slug_file(&path).unwrap_err();
        assert!(reason.contains("could not read the ClawHub slug file"));
        assert!(reason.contains("no-such-file"));
    }

    #[test]
    fn a_slug_file_that_is_not_in_the_expected_form_is_refused() {
        let not_json = temp_file("not-json", "<html>");
        assert!(read_slug_file(&not_json)
            .unwrap_err()
            .contains("not in the expected form"));
        let extra = temp_file(
            "extra",
            r#"{"schema":1,"source":"clawhub-skills","slugs":[],"note":"x"}"#,
        );
        assert!(read_slug_file(&extra)
            .unwrap_err()
            .contains("not in the expected form"));
    }

    #[test]
    fn a_slug_file_with_another_schema_or_source_is_refused() {
        let schema = temp_file(
            "schema",
            r#"{"schema":2,"source":"clawhub-skills","slugs":[]}"#,
        );
        assert!(read_slug_file(&schema)
            .unwrap_err()
            .contains("has schema 2; only 1 is read"));
        let source = temp_file("source", r#"{"schema":1,"source":"skills-sh","slugs":[]}"#);
        assert!(read_slug_file(&source)
            .unwrap_err()
            .contains("names source \"skills-sh\""));
    }

    #[test]
    fn a_slug_that_is_not_a_plain_name_is_refused() {
        let path = temp_file(
            "bad-slug",
            r#"{"schema":1,"source":"clawhub-skills","slugs":["ok","a/b"]}"#,
        );
        assert!(read_slug_file(&path)
            .unwrap_err()
            .contains("which is not a skill slug"));
        assert!(!valid_slug(""));
        assert!(!valid_slug(&"a".repeat(129)));
        assert!(!valid_slug("has space"));
    }
}
