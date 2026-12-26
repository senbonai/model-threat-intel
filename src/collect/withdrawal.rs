//! Mirrors a source's withdrawal into an existing record. The record is kept,
//! never deleted: it gets `withdrawn = true` and `withdrawn_on`, and the
//! withdrawal is written under its Corrections, with its date. A record that
//! is already withdrawn is left as it is.

use crate::date::Date;

const CORRECTIONS: &str = "## Corrections";
const NONE_YET: &str = "None yet.";
/// The first record schema that allows a withdrawal (records without the field are version 1).
const WITHDRAWN_SCHEMA: u32 = 3;

/// The record text with the withdrawal applied, `Ok(None)` when it was already
/// withdrawn, or a plain reason when the text has no place for the change.
pub fn withdraw_text(text: &str, on: Date, reason: &str) -> Result<Option<String>, String> {
    let (front, body) = split_front(text)?;
    if front.lines().any(|line| line.trim() == "withdrawn = true") {
        return Ok(None);
    }
    let front = add_withdrawn_lines(front, on)?;
    let body = add_correction(body, on, reason)?;
    Ok(Some(format!("+++\n{front}+++\n{body}")))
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

/// Adds the two withdrawal fields right after the `disputed` line, and raises the
/// schema to the first one that allows a withdrawal.
fn add_withdrawn_lines(front: &str, on: Date) -> Result<String, String> {
    let mut lines: Vec<String> = Vec::new();
    let mut placed = false;
    let mut versioned = false;
    for line in front.lines() {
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
        if line.trim_start().starts_with("disputed = ") {
            lines.push("withdrawn = true".into());
            lines.push(format!("withdrawn_on = {on}"));
            placed = true;
        }
    }
    if !placed {
        return Err("the record has no disputed line to place the withdrawal after".into());
    }
    if !versioned {
        lines.insert(0, format!("schema_version = {WITHDRAWN_SCHEMA}"));
    }
    Ok(lines.iter().map(|line| format!("{line}\n")).collect())
}

/// Replaces the placeholder under Corrections, or adds the entry after the
/// existing ones. The section runs to the next heading or the end.
fn add_correction(body: &str, on: Date, reason: &str) -> Result<String, String> {
    let start = body
        .find(CORRECTIONS)
        .ok_or("the record has no Corrections section")?;
    let after_heading = start + CORRECTIONS.len();
    let section_end = body[after_heading..]
        .find("\n## ")
        .map(|i| i + after_heading + 1)
        .unwrap_or(body.len());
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

    const RECORD: &str = "+++\nid = \"x\"\ndate = 2026-03-01\ndisputed = false\nstatus = \"live\"\n+++\n\n## Summary\nA summary.\n\n## Corrections\n\nNone yet. The post does not say more.\n\n## Sources\n\n- one\n";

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
        assert!(out.contains("## Corrections\n\n2026-03-09: GitHub withdrew GHSA-1.\n\nThe post does not say more.\n\n## Sources"));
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
        assert!(out.contains("2026-03-09: r.\n\nEarlier note.\n\n## Sources"));
        let last = RECORD.replace("\n## Sources\n\n- one\n", "");
        let out = withdraw_text(&last, on(), "r").unwrap().unwrap();
        assert!(out.ends_with("The post does not say more.\n\n"));
    }
}
