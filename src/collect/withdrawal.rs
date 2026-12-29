//! Mirrors a source's withdrawal into an existing record. The record is kept,
//! never deleted: it gets `withdrawn = true` and `withdrawn_on`, the lowest
//! severity and a summary that says it is withdrawn, and the withdrawal is
//! written under its Corrections, with its date. A record that is already
//! withdrawn is left as it is.

use crate::date::{stamp_on, Date};
use crate::generate::{self, Overrides};
use crate::record::{self, FirstSeen, SCHEMA_VERSION, WITHDRAWN_OPENING, WITHDRAWN_SEVERITY};

const SUMMARY: &str = "## Summary";
const CORRECTIONS: &str = "## Corrections";
const NONE_YET: &str = "None yet.";
/// The first record schema that allows a withdrawal (records without the field are version 1).
const WITHDRAWN_SCHEMA: u32 = 3;

/// The record text with the withdrawal applied, `Ok(None)` when it was already
/// withdrawn, or a plain reason when the text has no place for the change.
pub fn withdraw_text(text: &str, on: Date, reason: &str) -> Result<Option<String>, String> {
    if let Ok(mut r) = record::parse(text) {
        if r.schema_version >= SCHEMA_VERSION {
            if r.withdrawn {
                return Ok(None);
            }
            r.withdrawn = true;
            r.withdrawn_on = Some(on);
            r.severity = WITHDRAWN_SEVERITY.to_string();
            r.disputed = false;
            r.modified_at = Some(FirstSeen {
                day: on,
                text: stamp_on(on)?,
            });
            generate::apply(&mut r, &Overrides::default());
            return Ok(Some(generate::render(&r)));
        }
    }
    let (front, body) = split_front(text)?;
    if front.lines().any(|line| line.trim() == "withdrawn = true") {
        return Ok(None);
    }
    // A record graded C or D keeps its warning line, which its grade requires.
    let weak = front
        .lines()
        .any(|line| matches!(line.trim(), "confidence = \"C\"" | "confidence = \"D\""));
    let (front, was) = add_withdrawn_lines(front, on)?;
    let body = replace_summary(body, weak)?;
    let change = if was == WITHDRAWN_SEVERITY {
        "The summary is rewritten, as for any withdrawn record".to_string()
    } else {
        format!(
            "The summary is rewritten and the severity changes from {was} to {WITHDRAWN_SEVERITY}, as for any withdrawn record"
        )
    };
    let body = add_correction(&body, on, &format!("{reason}. {change}"))?;
    Ok(Some(format!("+++\n{front}+++\n{body}")))
}

/// Where a section's text starts and ends: it runs to the next heading or the end.
fn section_bounds(body: &str, heading: &str) -> Option<(usize, usize, usize)> {
    let start = body.find(heading)?;
    let after_heading = start + heading.len();
    let end = body[after_heading..]
        .find("\n## ")
        .map(|i| i + after_heading + 1)
        .unwrap_or(body.len());
    Some((start, after_heading, end))
}

/// Replaces the Summary with one that says the record is withdrawn and why, keeping
/// its warning lines when `keep_warnings` is set.
fn replace_summary(body: &str, keep_warnings: bool) -> Result<String, String> {
    let (start, after_heading, end) =
        section_bounds(body, SUMMARY).ok_or("the record has no Summary section")?;
    let mut section = format!("{SUMMARY}\n");
    if keep_warnings {
        for line in body[after_heading..end]
            .lines()
            .filter(|line| line.starts_with("> Warning:"))
        {
            section.push_str(line);
            section.push_str("\n\n");
        }
    }
    section.push_str(WITHDRAWN_OPENING);
    section.push_str(
        "its source withdrew the report. The source and the date are set out under Corrections. The record is kept so that its history stays visible.\n\n",
    );
    Ok(format!("{}{}{}", &body[..start], section, &body[end..]))
}

/// The front matter between the two `+++` lines, and the body after them.
fn split_front(text: &str) -> Result<(&str, &str), String> {
    let rest = text
        .strip_prefix("+++\n")
        .ok_or("the record has no front matter to withdraw")?;
    let end = rest
        .find("\n+++\n")
        .ok_or("the record front matter is not closed")?;
    Ok((&rest[..end + 1], &rest[end + "\n+++\n".len()..]))
}

/// Adds the two withdrawal fields right after the `disputed` line, which it settles,
/// sets the lowest severity and raises the schema to the first one that allows a
/// withdrawal. Returns the new front matter and the severity it had.
fn add_withdrawn_lines(front: &str, on: Date) -> Result<(String, String), String> {
    let mut lines: Vec<String> = Vec::new();
    let mut placed = false;
    let mut versioned = false;
    let mut was = None;
    for line in front.lines() {
        if let Some(value) = line.strip_prefix("severity = ") {
            was = Some(value.trim().trim_matches('"').to_string());
            lines.push(format!("severity = \"{WITHDRAWN_SEVERITY}\""));
            continue;
        }
        if line.trim_start().starts_with("disputed = ") {
            lines.push("disputed = false".into());
            lines.push("withdrawn = true".into());
            lines.push(format!("withdrawn_on = {on}"));
            placed = true;
            continue;
        }
        if line.trim_start().starts_with("schema_version") {
            let version: u32 = line
                .split('=')
                .nth(1)
                .and_then(|v| v.trim().parse().ok())
                .ok_or("the record's schema_version is not a whole number")?;
            lines.push(format!(
                "schema_version = {}",
                version.max(WITHDRAWN_SCHEMA)
            ));
            versioned = true;
        } else {
            lines.push(line.to_string());
        }
    }
    if !placed {
        return Err("the record has no disputed line to place the withdrawal after".into());
    }
    if !versioned {
        lines.insert(0, format!("schema_version = {WITHDRAWN_SCHEMA}"));
    }
    let was = was.ok_or("the record has no severity line to lower")?;
    Ok((lines.iter().map(|line| format!("{line}\n")).collect(), was))
}

/// Replaces the placeholder under Corrections, or adds the entry after the
/// existing ones. The section runs to the next heading or the end.
fn add_correction(body: &str, on: Date, reason: &str) -> Result<String, String> {
    let (start, after_heading, section_end) =
        section_bounds(body, CORRECTIONS).ok_or("the record has no Corrections section")?;
    let existing = body[after_heading..section_end].trim();
    let kept = existing.strip_prefix(NONE_YET).unwrap_or(existing).trim();
    let mut section = format!("{CORRECTIONS}\n\n{on}: {reason}.\n");
    if !kept.is_empty() {
        section.push('\n');
        section.push_str(kept);
        section.push('\n');
    }
    section.push('\n');
    Ok(format!(
        "{}{}{}",
        &body[..start],
        section,
        &body[section_end..]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORD: &str = "+++\nid = \"x\"\ndate = 2026-03-01\nseverity = \"high\"\nconfidence = \"B\"\ndisputed = false\nstatus = \"live\"\n+++\n\n## Summary\nA summary.\n\n## Corrections\n\nNone yet. The post does not say more.\n\n## Sources\n\n- one\n";

    fn on() -> Date {
        Date::parse("2026-03-09").unwrap()
    }

    #[test]
    fn the_withdrawal_fields_go_after_disputed_and_the_correction_replaces_none_yet() {
        let out = withdraw_text(RECORD, on(), "GitHub withdrew GHSA-1")
            .unwrap()
            .unwrap();
        assert!(
            out.contains("disputed = false\nwithdrawn = true\nwithdrawn_on = 2026-03-09\nstatus")
        );
        assert!(out.contains("## Corrections\n\n2026-03-09: GitHub withdrew GHSA-1. The summary is rewritten and the severity changes from high to low, as for any withdrawn record.\n\nThe post does not say more.\n\n## Sources"));
        assert!(!out.contains("None yet."));
        assert!(out.starts_with("+++\nschema_version = 3\n"));
    }

    #[test]
    fn a_record_on_schema_two_is_raised_to_three_and_a_newer_one_is_kept() {
        let two = RECORD.replace("+++\nid", "+++\nschema_version = 2\nid");
        assert!(withdraw_text(&two, on(), "r")
            .unwrap()
            .unwrap()
            .contains("schema_version = 3\n"));
        let four = RECORD.replace("+++\nid", "+++\nschema_version = 4\nid");
        assert!(withdraw_text(&four, on(), "r")
            .unwrap()
            .unwrap()
            .contains("schema_version = 4\n"));
        let bad = RECORD.replace("+++\nid", "+++\nschema_version = x\nid");
        assert!(withdraw_text(&bad, on(), "r")
            .unwrap_err()
            .contains("whole number"));
    }

    #[test]
    fn a_withdrawn_record_is_left_alone() {
        let once = withdraw_text(RECORD, on(), "first").unwrap().unwrap();
        assert!(withdraw_text(&once, on(), "again").unwrap().is_none());
    }

    #[test]
    fn a_text_with_no_place_for_the_change_is_refused_with_a_reason() {
        assert!(withdraw_text("no front", on(), "r")
            .unwrap_err()
            .contains("no front matter"));
        assert!(withdraw_text("+++\nid = 1\n", on(), "r")
            .unwrap_err()
            .contains("not closed"));
        let no_disputed = RECORD.replace("disputed = false\n", "");
        assert!(withdraw_text(&no_disputed, on(), "r")
            .unwrap_err()
            .contains("disputed line"));
        let no_corrections = RECORD.replace("## Corrections", "## Notes");
        assert!(withdraw_text(&no_corrections, on(), "r")
            .unwrap_err()
            .contains("Corrections section"));
    }

    #[test]
    fn a_section_with_no_placeholder_keeps_its_text_and_a_section_at_the_end_works() {
        let text = RECORD.replace("None yet. The post does not say more.", "Earlier note.");
        let out = withdraw_text(&text, on(), "r").unwrap().unwrap();
        assert!(out.contains("as for any withdrawn record.\n\nEarlier note.\n\n## Sources"));
        let last = RECORD.replace("\n## Sources\n\n- one\n", "");
        let out = withdraw_text(&last, on(), "r").unwrap().unwrap();
        assert!(out.ends_with("The post does not say more.\n\n"));
    }

    #[test]
    fn the_severity_is_lowered_and_the_summary_says_the_record_is_withdrawn() {
        let out = withdraw_text(RECORD, on(), "r").unwrap().unwrap();
        assert!(out.contains("severity = \"low\"\n"));
        assert!(!out.contains("severity = \"high\""));
        assert!(out.contains(
            "## Summary\nThis record is withdrawn because its source withdrew the report."
        ));
        assert!(!out.contains("A summary."));
    }

    #[test]
    fn a_record_already_at_the_lowest_severity_says_only_that_the_summary_changed() {
        let low = RECORD.replace("severity = \"high\"", "severity = \"low\"");
        let out = withdraw_text(&low, on(), "r").unwrap().unwrap();
        assert!(
            out.contains("2026-03-09: r. The summary is rewritten, as for any withdrawn record.")
        );
    }

    #[test]
    fn a_disputed_record_is_settled_and_its_warning_goes() {
        let disputed = RECORD
            .replace("disputed = false", "disputed = true")
            .replace("## Summary\n", "## Summary\n> Warning: contested.\n\n");
        let out = withdraw_text(&disputed, on(), "r").unwrap().unwrap();
        assert!(out.contains("disputed = false\nwithdrawn = true\n"));
        assert!(!out.contains("disputed = true"));
        assert!(!out.contains("> Warning:"));
    }

    #[test]
    fn a_weakly_graded_record_keeps_the_warning_its_grade_requires() {
        for grade in ["C", "D"] {
            let weak = RECORD
                .replace("confidence = \"B\"", &format!("confidence = \"{grade}\""))
                .replace("## Summary\n", "## Summary\n> Warning: second hand.\n\n");
            let out = withdraw_text(&weak, on(), "r").unwrap().unwrap();
            assert!(
                out.contains(
                    "## Summary\n> Warning: second hand.\n\nThis record is withdrawn because "
                ),
                "{grade}: {out}"
            );
        }
    }

    #[test]
    fn a_record_with_no_severity_or_summary_is_refused_with_a_reason() {
        let no_severity = RECORD.replace("severity = \"high\"\n", "");
        assert!(withdraw_text(&no_severity, on(), "r")
            .unwrap_err()
            .contains("severity line"));
        let no_summary = RECORD.replace("## Summary", "## Notes");
        assert!(withdraw_text(&no_summary, on(), "r")
            .unwrap_err()
            .contains("Summary section"));
    }
}

#[cfg(test)]
mod schema_5_tests {
    use super::*;
    use crate::generate::tests::sample;

    #[test]
    fn a_generated_record_is_withdrawn_through_the_generator_once() {
        let day = Date::parse("2026-12-30").unwrap();
        let text = generate::render(&sample());
        let done = withdraw_text(&text, day, "gone").unwrap().unwrap();
        let r = record::parse(&done).unwrap();
        assert_eq!(
            (r.withdrawn, r.severity.as_str(), r.verdict.as_str()),
            (true, "low", "withdrawn")
        );
        assert!(r.public_line.starts_with("Withdrawn on 2026-12-30"));
        assert_eq!(
            generate::canonical(&done, &Overrides::default()).unwrap(),
            done
        );
        assert_eq!(withdraw_text(&done, day, "gone").unwrap(), None);
    }
}
