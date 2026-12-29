//! The merge policy (Q-949). A candidate may be merged automatically only when
//! its grade is A or B, a primary source backs it, no source disputes it, no
//! existing record names the same repository, its categories are in the
//! taxonomy, and, for a malicious model, the source states the proof-of-concept
//! flag. Gates (validate, build check, infrastructure gate, the changed-paths
//! check and the CI checks) are run by the workflow before a merge. Every other
//! candidate is held and gets a ticket.

use serde_json::{json, Value};

use super::candidate::{Candidate, MALICIOUS};
use crate::taxonomy::Taxonomy;

/// Why a record from a source that did not answer in full is held.
pub const SOURCE_FAILED: &str = "its source did not answer in full";

/// The outcome for one candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Merge,
    Hold(Vec<String>),
}

/// The reasons a candidate is held, empty when it may merge.
pub fn hold_reasons(c: &Candidate, taxonomy: &Taxonomy, repo_conflict: bool) -> Vec<String> {
    let mut reasons = Vec::new();
    if c.confidence != 'A' && c.confidence != 'B' {
        reasons.push(format!("grade {} is below B", c.confidence));
    }
    if !c.sources.iter().any(|s| s.primary) {
        reasons.push("no primary source backs it".to_string());
    }
    if c.disputed {
        reasons.push("a source disputes it".to_string());
    }
    if repo_conflict {
        reasons.push("an existing record names the same repository".to_string());
    }
    if c.kind == MALICIOUS && c.defaulted.iter().any(|f| f == "poc") {
        reasons.push("the source does not say whether it is a proof of concept".to_string());
    }
    let unknown: Vec<&str> = c
        .categories
        .iter()
        .filter(|id| taxonomy.get(id).is_none())
        .map(String::as_str)
        .collect();
    if c.categories.is_empty() || !unknown.is_empty() {
        reasons.push("the category is not known to the taxonomy".to_string());
    }
    reasons
}

/// Merge when no reason holds the candidate back, otherwise hold it with the reasons.
pub fn decide(c: &Candidate, taxonomy: &Taxonomy, repo_conflict: bool) -> Decision {
    let reasons = hold_reasons(c, taxonomy, repo_conflict);
    if reasons.is_empty() {
        Decision::Merge
    } else {
        Decision::Hold(reasons)
    }
}

/// A ticket for a held candidate. `high` when a dispute, a conflict or a
/// malicious model is involved, `medium` otherwise.
pub fn ticket(c: &Candidate, reasons: &[String], repo_conflict: bool) -> Value {
    let severity = if c.disputed || repo_conflict || c.kind == MALICIOUS {
        "high"
    } else {
        "medium"
    };
    json!({
        "record_id": super::candidate::id_for(c.date, &c.url),
        "pull_request": Value::Null,
        "title": c.title,
        "grade": c.confidence.to_string(),
        "kind": c.kind,
        "reason": reasons.join("; "),
        "reasons": reasons,
        "severity": severity,
        "status": "needs-operator",
    })
}

#[cfg(test)]
mod tests {
    use super::super::candidate::{grade, MALICIOUS, RUNTIME};
    use super::*;
    use crate::date::Date;
    use crate::record::{Source, Subject};

    fn taxonomy() -> Taxonomy {
        Taxonomy::load(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/taxonomy/categories.toml"
        )))
        .unwrap()
    }

    /// A candidate that passes every rule, to be broken one rule at a time.
    fn good() -> Candidate {
        Candidate {
            kind: RUNTIME,
            url: "https://github.com/o/r/security/advisories/GHSA-aaaa-bbbb-cccc".into(),
            title: "Remote code execution".into(),
            date: Date::parse("2026-03-01").unwrap(),
            categories: vec!["MT-RUNNER-EXEC".into()],
            layer: "runner".into(),
            severity: "high".into(),
            confidence: grade(true, false),
            poc: false,
            disputed: false,
            subjects: vec![],
            affected: vec![],
            sources: vec![Source {
                url: "https://github.com/o/r/security/advisories/GHSA-aaaa-bbbb-cccc".into(),
                publisher: "GitHub Security Advisories".into(),
                published: Date::parse("2026-03-01").unwrap(),
                primary: true,
                analyst: None,
            }],
            summary: "Remote code execution".into(),
            advisory_ids: vec!["GHSA-aaaa-bbbb-cccc".into()],
            defaulted: vec!["poc".into(), "real_harm".into()],
        }
    }

    fn malicious() -> Candidate {
        Candidate {
            kind: MALICIOUS,
            categories: vec!["MT-EXEC-DESERIALISE".into()],
            layer: "file".into(),
            defaulted: vec!["poc".into(), "severity".into(), "real_harm".into()],
            subjects: vec![Subject {
                hub: "huggingface".into(),
                repo: "evil-org/bad-model".into(),
                revision: String::new(),
                files: vec![],
            }],
            ..good()
        }
    }

    #[test]
    fn a_grade_b_primary_runtime_candidate_merges() {
        assert_eq!(decide(&good(), &taxonomy(), false), Decision::Merge);
    }

    #[test]
    fn a_grade_a_candidate_merges_too() {
        let mut c = good();
        c.confidence = grade(true, true);
        assert_eq!(decide(&c, &taxonomy(), false), Decision::Merge);
    }

    #[test]
    fn grade_c_is_held() {
        let mut c = good();
        c.confidence = grade(false, false);
        let reasons = hold_reasons(&c, &taxonomy(), false);
        assert!(reasons.iter().any(|r| r.contains("grade C is below B")));
    }

    #[test]
    fn no_primary_source_is_held() {
        let mut c = good();
        c.sources[0].primary = false;
        let reasons = hold_reasons(&c, &taxonomy(), false);
        assert!(reasons.contains(&"no primary source backs it".to_string()));
    }

    #[test]
    fn a_disputed_candidate_is_held() {
        let mut c = good();
        c.disputed = true;
        assert!(hold_reasons(&c, &taxonomy(), false).contains(&"a source disputes it".to_string()));
    }

    #[test]
    fn a_repository_already_in_the_archive_is_held() {
        assert!(hold_reasons(&malicious(), &taxonomy(), true)
            .contains(&"an existing record names the same repository".to_string()));
    }

    #[test]
    fn a_malicious_model_without_a_stated_poc_flag_is_held() {
        let reasons = hold_reasons(&malicious(), &taxonomy(), false);
        assert!(reasons.iter().any(|r| r.contains("proof of concept")));
        let mut stated = malicious();
        stated.defaulted = vec!["severity".into()];
        assert_eq!(decide(&stated, &taxonomy(), false), Decision::Merge);
    }

    #[test]
    fn an_unknown_or_missing_category_is_held() {
        let mut unknown = good();
        unknown.categories = vec!["MT-NOT-REAL".into()];
        assert!(hold_reasons(&unknown, &taxonomy(), false)
            .contains(&"the category is not known to the taxonomy".to_string()));
        let mut none = good();
        none.categories.clear();
        assert!(hold_reasons(&none, &taxonomy(), false)
            .contains(&"the category is not known to the taxonomy".to_string()));
    }

    #[test]
    fn several_reasons_are_all_listed() {
        let mut c = good();
        c.confidence = 'C';
        c.disputed = true;
        match decide(&c, &taxonomy(), true) {
            Decision::Hold(reasons) => assert_eq!(reasons.len(), 3),
            Decision::Merge => panic!("should be held"),
        }
    }

    #[test]
    fn a_ticket_names_the_record_its_reasons_and_its_severity() {
        let c = malicious();
        let reasons = hold_reasons(&c, &taxonomy(), true);
        let t = ticket(&c, &reasons, true);
        assert_eq!(t["status"], "needs-operator");
        assert_eq!(t["severity"], "high");
        assert_eq!(t["reasons"].as_array().unwrap().len(), reasons.len());
        assert!(t["record_id"].as_str().unwrap().starts_with("2026-03-01-"));
        assert!(t["pull_request"].is_null());
        let mut quiet = good();
        quiet.confidence = 'C';
        let low = ticket(&quiet, &["grade C is below B".into()], false);
        assert_eq!(low["severity"], "medium");
    }
}
