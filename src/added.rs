//! Fills the `added` date of records that lack one, from git history.
//!
//! The date is the UTC day of the first commit that added the record's file, so every
//! full clone of the same history gives the same answer.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::date::Date;
use crate::record;
use crate::source::{FsRecords, RecordSource};

/// What a backfill did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Backfill {
    /// The records that were given a date.
    pub dated: usize,
    /// The records with no date that git has never seen.
    pub uncommitted: Vec<String>,
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("TZ", "UTC0")
        .output()
        .map_err(|e| format!("cannot run git in {}: {e}", root.display()))?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed in {}: {}",
            args.first().copied().unwrap_or_default(),
            root.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The first day each record file was added, keyed by its file name. A file name is the
/// record's id, so a record that moves to another month folder keeps its first date.
fn first_days(root: &Path) -> Result<BTreeMap<String, Date>, String> {
    // git would otherwise answer from any clone that happens to hold this folder.
    if !root.join(".git").exists() {
        return Err(format!("{} is not the top of a git clone", root.display()));
    }
    if git(root, &["rev-parse", "--is-shallow-repository"])?.trim() == "true" {
        return Err(
            "the clone is shallow, so it does not hold the dates; fetch the whole history".into(),
        );
    }
    let log = git(
        root,
        &[
            "log",
            "--diff-filter=A",
            "--no-renames",
            "--date=format-local:%Y-%m-%d",
            "--format=@%cd",
            "--name-only",
            "--",
            "records",
        ],
    )?;
    let mut days: BTreeMap<String, Date> = BTreeMap::new();
    let mut day = None;
    for line in log.lines() {
        if let Some(text) = line.strip_prefix('@') {
            day = Some(Date::parse(text)?);
        } else if let (Some(day), Some(name)) = (day, line.rsplit('/').next()) {
            if !name.is_empty() {
                days.entry(name.to_string())
                    .and_modify(|first| *first = day.min(*first))
                    .or_insert(day);
            }
        }
    }
    Ok(days)
}

/// The record with `added = day` written after its `disclosed` line.
fn insert(text: &str, day: Date) -> Option<String> {
    let header_end = text.find("\n+++\n")?;
    let start = text[..header_end].find("\ndisclosed = ")? + 1;
    let after = start + text[start..].find('\n')? + 1;
    Some(format!(
        "{}added = {day}\n{}",
        &text[..after],
        &text[after..]
    ))
}

/// Writes the date into every record under `root` that lacks one.
pub fn backfill(root: &Path) -> Result<Backfill, String> {
    let days = first_days(root)?;
    let (files, problems) = FsRecords::new(root).files()?;
    if let Some(first) = problems.first() {
        return Err(first.to_string());
    }
    let mut report = Backfill::default();
    for file in files {
        let path = file.path;
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let parsed = record::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        if parsed.added.is_some() {
            continue;
        }
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Some(day) = days.get(&name) else {
            report.uncommitted.push(name);
            continue;
        };
        let dated = insert(&text, *day)
            .ok_or_else(|| format!("{}: no disclosed line in the header", path.display()))?;
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, dated)
            .map_err(|e| format!("cannot write {}: {e}", temporary.display()))?;
        fs::rename(&temporary, &path)
            .map_err(|e| format!("cannot move {} into place: {e}", temporary.display()))?;
        report.dated += 1;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::tests::GOOD;
    use std::path::PathBuf;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mti-added-{name}-{}", std::process::id()));
        if dir.exists() {
            fs::remove_dir_all(&dir).unwrap();
        }
        fs::create_dir_all(dir.join("records/2026-11")).unwrap();
        dir
    }

    fn commit(dir: &Path, when: &str) {
        for args in [
            vec!["add", "records"],
            vec![
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.org",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-qm",
                "add",
            ],
        ] {
            let done = Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(&args)
                .env("GIT_COMMITTER_DATE", when)
                .status()
                .unwrap();
            assert!(done.success());
        }
    }

    #[test]
    fn a_record_gets_the_utc_day_it_was_first_committed() {
        let dir = scratch("dates");
        git(&dir, &["init", "-q"]).unwrap();
        let first = dir.join("records/2026-11/2026-11-27-example.md");
        fs::write(&first, GOOD).unwrap();
        // Late evening west of Greenwich is the next day in UTC.
        commit(&dir, "2026-12-01T23:30:00-05:00");
        fs::write(
            dir.join("records/2026-11/uncommitted.md"),
            GOOD.replace("2026-11-27-example", "uncommitted"),
        )
        .unwrap();
        let report = backfill(&dir).unwrap();
        assert_eq!(report.dated, 1);
        assert_eq!(report.uncommitted, ["uncommitted.md"]);
        let text = fs::read_to_string(&first).unwrap();
        assert!(text.contains("disclosed = 2026-11-27\nadded = 2026-12-02\n"));
        assert_eq!(
            record::parse(&text).unwrap().added_on().to_string(),
            "2026-12-02"
        );
        assert_eq!(backfill(&dir).unwrap().dated, 0);
        assert_eq!(fs::read_to_string(&first).unwrap(), text);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_folder_without_git_is_refused_with_a_reason() {
        let dir = scratch("nogit");
        let reason = backfill(&dir).unwrap_err();
        assert!(reason.contains("not the top of a git clone"), "{reason}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_header_without_a_disclosed_line_cannot_be_dated() {
        assert_eq!(
            insert("+++\nid = 1\n+++\n", Date::parse("2026-12-01").unwrap()),
            None
        );
    }
}
