//! ClawHub's own scan verdicts for skills (`clawhub-scan`). One request per skill to its scan route.
//! A verdict that flags the skill (malware blocked, suspicious, or a status other than clean) is a lead,
//! labelled as ClawHub's verdict and graded C; it never becomes an archive record or our finding. A
//! clean verdict is a refusal with its reason. Scanner names the adapter does not know are drift, so a
//! new scanner stops the source instead of being read as clean.

use serde_json::Value;

use super::fetch::Fetch;
use super::source::{self, run_source, Contract, Drift, Outcome, Unit};
use super::{Skips, SourceRun};
use crate::date::Date;

/// The scanner keys this adapter reads inside a verdict.
pub const KNOWN_SCANNERS: [&str; 2] = ["llm", "skillspector"];
/// The statuses this adapter reads. A status outside this set is drift.
pub const KNOWN_STATUSES: [&str; 3] = ["clean", "suspicious", "malicious"];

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
        Ok(Verdict {
            slug: slug.clone(),
            version: version.to_string(),
            status: status.to_string(),
            malware_blocked: flag(moderation, "isMalwareBlocked")?,
            suspicious: flag(moderation, "isSuspicious")?,
            severity,
        })
    }

    fn normalise(&self, item: &Verdict, _since: Date) -> Result<Outcome, &'static str> {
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
}
