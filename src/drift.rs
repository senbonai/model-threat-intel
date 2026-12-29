//! Holds every record file to the generator: a file that differs from what the generator writes
//! was edited by hand, or is older than its templates.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::generate::{self, Overrides};
use crate::record::{self, SCHEMA_VERSION};
use crate::source::{FsRecords, RecordSource};
use crate::Problem;

/// Checks the records under `root`, or only those in `changed`. Across the whole tree it also
/// refuses an alias that two records claim, or that is still in use as an id.
pub fn check(root: &Path, changed: Option<&BTreeSet<PathBuf>>) -> Result<Vec<Problem>, String> {
    let overrides = Overrides::load(root)?;
    let source = FsRecords::new(root);
    let (files, _) = source.files()?;
    let mut problems = Vec::new();
    let mut ids = BTreeSet::new();
    let mut aliases: BTreeMap<String, PathBuf> = BTreeMap::new();
    for file in files {
        let text = source.read(&file)?;
        // A file that does not parse is already reported by the record checks.
        let Ok(parsed) = record::parse(&text) else {
            continue;
        };
        ids.insert(parsed.id.clone());
        for alias in &parsed.aliases {
            if aliases.insert(alias.clone(), file.path.clone()).is_some() {
                problems.push(problem(
                    &file.path,
                    format!("the alias '{alias}' is claimed by another record too"),
                ));
            }
        }
        if changed.is_some_and(|only| !only.contains(&file.path)) {
            continue;
        }
        if parsed.schema_version < SCHEMA_VERSION {
            problems.push(problem(
                &file.path,
                format!("is older than schema {SCHEMA_VERSION}; run mti migrate"),
            ));
        } else if generate::canonical(&text, &overrides)? != text {
            problems.push(problem(
                &file.path,
                "is not what the generator writes; change the templates or the overrides, then run mti regenerate".into(),
            ));
        }
    }
    for (alias, path) in aliases {
        if ids.contains(&alias) {
            problems.push(problem(
                &path,
                format!("the alias '{alias}' is still a record id"),
            ));
        }
    }
    problems.sort();
    Ok(problems)
}

/// Writes every record on the current schema again through the generator. Returns how many
/// files changed.
pub fn regenerate(root: &Path) -> Result<usize, String> {
    let overrides = Overrides::load(root)?;
    let source = FsRecords::new(root);
    let (files, problems) = source.files()?;
    if let Some(first) = problems.first() {
        return Err(first.to_string());
    }
    let mut changed = 0;
    for file in files {
        let text = source.read(&file)?;
        let fail = |e: String| format!("{}: {e}", file.path.display());
        if record::parse(&text).map_err(fail)?.schema_version < SCHEMA_VERSION {
            continue;
        }
        let new = generate::canonical(&text, &overrides).map_err(fail)?;
        if new != text {
            let tmp = file.path.with_extension("tmp");
            fs::write(&tmp, new).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
            fs::rename(&tmp, &file.path)
                .map_err(|e| format!("cannot move {} into place: {e}", tmp.display()))?;
            changed += 1;
        }
    }
    Ok(changed)
}

fn problem(path: &Path, reason: String) -> Problem {
    Problem {
        path: path.to_path_buf(),
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::tests::sample;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mti-dr-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("records/2026-11")).unwrap();
        dir
    }

    fn put(dir: &Path, name: &str, text: &str) -> PathBuf {
        let path = dir.join(format!("records/2026-11/{name}.md"));
        fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn a_generated_record_passes_and_a_hand_edit_is_found_and_undone() {
        let dir = folder("edit");
        let good = generate::render(&sample());
        let path = put(&dir, "2026-11-27-example", &good);
        assert!(check(&dir, None).unwrap().is_empty());
        assert_eq!(regenerate(&dir).unwrap(), 0);
        fs::write(
            &path,
            good.replace("\"Proof of concept,", "\"A proof of concept,"),
        )
        .unwrap();
        let found = check(&dir, None).unwrap();
        assert!(found[0].reason.contains("generator writes"));
        assert!(check(&dir, Some(&BTreeSet::new())).unwrap().is_empty());
        assert_eq!(regenerate(&dir).unwrap(), 1);
        assert_eq!(fs::read_to_string(&path).unwrap(), good);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_old_record_is_reported_and_left_alone_by_regenerate() {
        let dir = folder("old");
        put(&dir, "2026-11-27-example", record::tests::GOOD);
        assert!(check(&dir, None).unwrap()[0].reason.contains("mti migrate"));
        assert_eq!(regenerate(&dir).unwrap(), 0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_alias_may_be_claimed_once_and_never_still_be_in_use() {
        let dir = folder("alias");
        let mut one = sample();
        one.aliases = vec!["2026-11-27-gone".into(), "2026-11-27-two".into()];
        let mut two = sample();
        two.id = "2026-11-27-two".into();
        two.aliases = vec!["2026-11-27-gone".into()];
        put(&dir, "2026-11-27-example", &generate::render(&one));
        put(&dir, "2026-11-27-two", &generate::render(&two));
        let found: Vec<String> = check(&dir, None)
            .unwrap()
            .iter()
            .map(|p| p.reason.clone())
            .collect();
        assert!(found.iter().any(|r| r.contains("claimed by another")));
        assert!(found.iter().any(|r| r.contains("still a record id")));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn faults_are_passed_on_or_left_to_the_record_checks() {
        let dir = folder("faults");
        put(&dir, "2026-11-27-bad", "no header");
        assert!(check(&dir, None).unwrap().is_empty());
        assert!(regenerate(&dir).unwrap_err().contains("+++"));
        fs::write(dir.join("records/stray"), "x").unwrap();
        assert!(regenerate(&dir).is_err());
        assert!(check(&dir.join("none"), None).is_err());
        assert!(regenerate(&dir.join("none")).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
