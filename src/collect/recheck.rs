//! The daily recheck. Each day checks one bucket of records (see [`Scope`]), so each
//! record is checked about once a week. Each record's sources are fetched to see that they still
//! resolve, and each Hugging Face repository is asked about. A repository that
//! answers 200 is `live`, and one that answers 404 is `removed`. An
//! unauthenticated Hugging Face request gets 401 for a missing repository as
//! well as a private one, so 401 and 403 leave the status `unknown` unless a
//! read token is given. Records are rewritten only in their status lines, and
//! a dead source is reported, not deleted.

use std::fs;
use std::time::Duration;

use super::fetch::{Fetch, Reply};
use super::{load_archive, Report};
use crate::build;
use crate::date::{stamp_on, Date};
use crate::generate::{self, Overrides};
use crate::record::Record;
use crate::record::{self, FirstSeen, SCHEMA_VERSION};
use crate::validate;
use std::path::Path;

/// How fast the recheck asks. The live run waits between requests and waits
/// longer once after a rate limit; tests use none of either.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pacing {
    pub pause: Duration,
    pub retry_wait: Duration,
}

impl Pacing {
    /// One request a second, and a minute's wait after a 429 before one retry.
    pub const LIVE: Pacing = Pacing {
        pause: Duration::from_secs(1),
        retry_wait: Duration::from_secs(60),
    };
    pub const NONE: Pacing = Pacing {
        pause: Duration::ZERO,
        retry_wait: Duration::ZERO,
    };
}

/// Runs one paced request made by `send`. A 429 is retried once after the retry wait.
pub fn paced(
    pacing: Pacing,
    mut send: impl FnMut() -> Result<Reply, String>,
) -> Result<Reply, String> {
    std::thread::sleep(pacing.pause);
    let reply = send()?;
    if reply.status == 429 {
        std::thread::sleep(pacing.retry_wait);
        return send();
    }
    Ok(reply)
}

/// One paced GET request.
fn fetch_paced(
    fetch: &dyn Fetch,
    url: &str,
    headers: &[(&str, String)],
    pacing: Pacing,
) -> Result<Reply, String> {
    paced(pacing, || fetch.get(url, headers))
}

/// Which records a run checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Every record in the archive.
    All,
    /// The records due today, at most `limit` of them. Each record is due on one day in
    /// [`BUCKETS`], so the whole archive is checked once a week.
    Today { limit: Option<usize> },
}

/// The number of daily buckets. A record belongs to one bucket, fixed by its id.
pub const BUCKETS: i64 = 7;
/// A removed record is checked on its bucket's day once in this many weeks.
pub const REMOVED_WEEKS: i64 = 4;

/// The bucket of a record, from the FNV-1a hash of its id, so it never moves.
pub fn bucket(id: &str) -> i64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in id.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    (hash % BUCKETS as u64) as i64
}

/// The bucket whose records are checked on `today`.
pub fn day_bucket(today: Date) -> i64 {
    today.days_since_epoch().rem_euclid(BUCKETS)
}

/// Whether a record is due on `today` under the daily buckets.
pub fn due_on(record: &Record, today: Date) -> bool {
    let own = bucket(&record.id);
    if own != day_bucket(today) {
        return false;
    }
    if record.status == "removed" {
        let week = today.days_since_epoch().div_euclid(7);
        return week.rem_euclid(REMOVED_WEEKS) == own.rem_euclid(REMOVED_WEEKS);
    }
    true
}

fn now(today: Date) -> Result<FirstSeen, String> {
    Ok(FirstSeen {
        day: today,
        text: stamp_on(today)?,
    })
}

/// The record with its status as checked today. A schema 5 record is written out again by the
/// generator, since its public line states the status.
fn restate(text: &str, status: &str, today: Date, overrides: &Overrides) -> Result<String, String> {
    let parsed = record::parse(text)?;
    if parsed.schema_version < SCHEMA_VERSION {
        return set_header_value(text, "status", &format!("\"{status}\""))
            .and_then(|t| set_header_value(&t, "status_checked", &today.to_string()));
    }
    let mut r = parsed;
    if r.status != status {
        r.modified_at = Some(now(today)?);
        r.removed = (status == "removed").then_some(today);
        r.status = status.to_string();
    }
    r.status_checked = today;
    generate::apply(&mut r, overrides);
    Ok(generate::render(&r))
}

/// Runs the recheck and rewrites the status lines that changed. `scope` picks the records checked.
pub fn run(
    fetch: &dyn Fetch,
    root: &Path,
    today: Date,
    hf_token: Option<&str>,
    pacing: Pacing,
    scope: Scope,
) -> Result<Report, String> {
    let (taxonomy, loaded) = load_archive(root)?;
    let overrides = Overrides::load(root)?;
    let mut problems: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut sources_checked = 0usize;
    let mut changed = 0usize;
    let mut refreshed = 0usize;
    let (due, limit): (Vec<&Record>, Option<usize>) = match scope {
        Scope::All => (loaded.records.iter().collect(), None),
        Scope::Today { limit } => (
            loaded.records.iter().filter(|r| due_on(r, today)).collect(),
            limit,
        ),
    };
    let checked: &[&Record] = &due[..limit.map_or(due.len(), |n| n.min(due.len()))];

    for &record in checked {
        for source in &record.sources {
            sources_checked += 1;
            match fetch_paced(fetch, &source.url, &[], pacing) {
                Ok(reply) if (200..300).contains(&reply.status) => {}
                Ok(reply) if reply.status == 429 || reply.status >= 500 => notes.push(format!(
                    "{}: could not check source (HTTP {}): {}",
                    record.id, reply.status, source.url
                )),
                Ok(reply) if reply.status == 401 || reply.status == 403 => notes.push(format!(
                    "{}: source needs sign in to check (HTTP {}): {}",
                    record.id, reply.status, source.url
                )),
                Ok(reply) => problems.push(format!(
                    "{}: source does not resolve (HTTP {}): {}",
                    record.id, reply.status, source.url
                )),
                Err(reason) => problems.push(format!(
                    "{}: source could not be reached ({reason})",
                    record.id
                )),
            }
        }
        let Some(new_status) = hub_status(fetch, record, hf_token, pacing, &mut notes) else {
            continue;
        };
        if new_status == record.status && record.status_checked == today {
            continue;
        }
        let path = root
            .join("records")
            .join(record.date.month_folder())
            .join(format!("{}.md", record.id));
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let text = restate(&text, new_status, today, &overrides)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        refreshed += 1;
        if new_status != record.status {
            changed += 1;
        }
    }

    if refreshed > 0 {
        let reloaded = validate::load(root, &taxonomy)?;
        if let Some(first) = reloaded.problems.first() {
            return Err(format!("the rechecked records do not validate: {first}"));
        }
        let readme_path = root.join("README.md");
        let readme = fs::read_to_string(&readme_path)
            .map_err(|e| format!("cannot read {}: {e}", readme_path.display()))?;
        let files = build::render(&reloaded.records, &taxonomy, &readme, today)?;
        build::write_archive(root, &files)?;
    }

    let bucket = match scope {
        Scope::All => "every bucket".to_string(),
        Scope::Today { .. } => format!("bucket {} of {BUCKETS}", day_bucket(today)),
    };
    let mut lines = vec![
        format!(
            "recheck: {bucket} holds {} of {} records; {} checked on {today}, {sources_checked} sources",
            due.len(),
            loaded.records.len(),
            checked.len()
        ),
        format!("status lines rewritten: {refreshed} ({changed} changed status)"),
        format!("sources that do not resolve: {}", problems.len()),
    ];
    lines.extend(problems.iter().map(|p| format!("  {p}")));
    lines.extend(notes.iter().map(|n| format!("  note: {n}")));
    Ok(Report {
        text: lines.join("\n"),
        code: 0,
    })
}

/// The status a Hugging Face repository gives, or `None` when it cannot be told.
fn hub_status(
    fetch: &dyn Fetch,
    record: &Record,
    hf_token: Option<&str>,
    pacing: Pacing,
    notes: &mut Vec<String>,
) -> Option<&'static str> {
    let subject = record.subjects.iter().find(|s| s.hub == "huggingface")?;
    let url = format!("https://huggingface.co/api/models/{}", subject.repo);
    let headers: Vec<(&str, String)> = match hf_token {
        Some(token) => vec![("Authorization", format!("Bearer {token}"))],
        None => vec![],
    };
    match fetch_paced(fetch, &url, &headers, pacing) {
        Ok(reply) => match reply.status {
            200 => Some("live"),
            404 => Some("removed"),
            401 | 403 => {
                notes.push(format!(
                    "{}: Hugging Face said HTTP {} for {}; a read token is needed to tell removed from private",
                    record.id, reply.status, subject.repo
                ));
                None
            }
            other => {
                notes.push(format!(
                    "{}: could not check {} (HTTP {other})",
                    record.id, subject.repo
                ));
                None
            }
        },
        Err(reason) => {
            notes.push(format!(
                "{}: could not check {} ({reason})",
                record.id, subject.repo
            ));
            None
        }
    }
}

/// Replaces the value of one `key = ...` line in a record's header.
pub fn set_header_value(text: &str, key: &str, literal: &str) -> Result<String, String> {
    let prefix = format!("{key} = ");
    let mut out = String::with_capacity(text.len());
    let mut inside = false;
    let mut opened = false;
    let mut replaced = false;
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches('\n');
        if !opened && bare == "+++" {
            opened = true;
            inside = true;
            out.push_str(line);
            continue;
        }
        if inside && bare == "+++" {
            inside = false;
        }
        if inside && bare.starts_with(&prefix) {
            out.push_str(&format!("{prefix}{literal}\n"));
            replaced = true;
            continue;
        }
        out.push_str(line);
    }
    if replaced {
        Ok(out)
    } else {
        Err(format!("the header has no '{key}' line"))
    }
}

#[cfg(test)]
mod tests {
    use super::super::fetch::canned::Canned;
    use super::*;
    use std::path::PathBuf;

    fn record_text(id: &str, repo: &str, status: &str, checked: &str, url: &str) -> String {
        format!(
            "+++\nid = \"{id}\"\nkind = \"malicious-model\"\ntitle = \"An example\"\ndate = 2026-11-27\ndate_precision = \"day\"\ndisclosed = 2026-11-27\ncategory = [\"MT-EXEC-DESERIALISE\"]\nlayer = \"file\"\nseverity = \"critical\"\nconfidence = \"B\"\nreal_harm = \"none-known\"\npoc = true\nstatus = \"{status}\"\nstatus_checked = {checked}\ndisputed = false\n\n[[subjects]]\nhub = \"huggingface\"\nrepo = \"{repo}\"\nrevision = \"\"\nfiles = []\n\n[[sources]]\nurl = \"{url}\"\npublisher = \"Example Labs\"\npublished = 2026-11-27\nprimary = true\n+++\n\n## Summary\nA proof of concept.\n\n## Sources\n\n## Corrections\n\nNone yet.\n"
        )
    }

    fn archive(name: &str, records: &[(&str, String)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mti-recheck-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("taxonomy")).unwrap();
        fs::create_dir_all(dir.join("records/2026-11")).unwrap();
        fs::copy(
            concat!(env!("CARGO_MANIFEST_DIR"), "/taxonomy/categories.toml"),
            dir.join("taxonomy/categories.toml"),
        )
        .unwrap();
        fs::write(
            dir.join("README.md"),
            "# Archive\n\n<!-- BEGIN:generated -->\nold\n<!-- END:generated -->\n",
        )
        .unwrap();
        for (id, text) in records {
            fs::write(dir.join("records/2026-11").join(format!("{id}.md")), text).unwrap();
        }
        dir
    }

    fn today() -> Date {
        Date::parse("2026-12-25").unwrap()
    }

    fn status_of(root: &Path, id: &str) -> String {
        let text =
            fs::read_to_string(root.join("records/2026-11").join(format!("{id}.md"))).unwrap();
        text.lines()
            .find(|l| l.starts_with("status = "))
            .unwrap()
            .to_string()
    }

    #[test]
    fn a_live_repo_is_marked_live_and_a_missing_one_removed() {
        let root = archive(
            "live-removed",
            &[
                (
                    "2026-11-27-live",
                    record_text(
                        "2026-11-27-live",
                        "owner/name",
                        "unknown",
                        "2026-11-27",
                        "https://example.org/a",
                    ),
                ),
                (
                    "2026-11-27-gone",
                    record_text(
                        "2026-11-27-gone",
                        "gone/repo",
                        "live",
                        "2026-11-27",
                        "https://example.org/b",
                    ),
                ),
            ],
        );
        let fetch = Canned::new(vec![
            ("https://example.org/", 200, "page"),
            ("https://huggingface.co/api/models/owner/name", 200, "{}"),
            (
                "https://huggingface.co/api/models/gone/repo",
                404,
                "missing",
            ),
        ]);
        let report = run(
            &fetch,
            &root,
            today(),
            Some("tok"),
            Pacing::NONE,
            Scope::All,
        )
        .unwrap();
        assert_eq!(report.code, 0);
        assert!(
            report
                .text
                .contains("status lines rewritten: 2 (2 changed status)"),
            "{}",
            report.text
        );
        assert_eq!(status_of(&root, "2026-11-27-live"), "status = \"live\"");
        assert_eq!(status_of(&root, "2026-11-27-gone"), "status = \"removed\"");
        let text = fs::read_to_string(root.join("records/2026-11/2026-11-27-live.md")).unwrap();
        assert!(text.contains("status_checked = 2026-12-25"));
        let requests = fetch.requests.borrow();
        assert!(requests
            .iter()
            .any(|(_, h)| h.contains(&"Authorization".to_string())));
        drop(requests);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn without_a_token_a_401_leaves_the_status_alone_and_says_why() {
        let root = archive(
            "unauth",
            &[(
                "2026-11-27-priv",
                record_text(
                    "2026-11-27-priv",
                    "owner/name",
                    "unknown",
                    "2026-11-27",
                    "https://example.org/a",
                ),
            )],
        );
        let fetch = Canned::new(vec![
            ("https://example.org/", 200, "page"),
            (
                "https://huggingface.co/",
                401,
                "Invalid username or password.",
            ),
        ]);
        let report = run(&fetch, &root, today(), None, Pacing::NONE, Scope::All).unwrap();
        assert!(
            report.text.contains("read token is needed"),
            "{}",
            report.text
        );
        assert!(report.text.contains("status lines rewritten: 0"));
        assert_eq!(status_of(&root, "2026-11-27-priv"), "status = \"unknown\"");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_source_that_needs_sign_in_is_noted_not_counted_as_dead() {
        let root = archive(
            "signin",
            &[(
                "2026-11-27-priv",
                record_text(
                    "2026-11-27-priv",
                    "owner/name",
                    "unknown",
                    "2026-11-27",
                    "https://example.org/a",
                ),
            )],
        );
        let fetch = Canned::new(vec![
            ("https://example.org/", 401, "sign in"),
            (
                "https://huggingface.co/",
                401,
                "Invalid username or password.",
            ),
        ]);
        let report = run(&fetch, &root, today(), None, Pacing::NONE, Scope::All).unwrap();
        assert!(
            report
                .text
                .contains("source needs sign in to check (HTTP 401)"),
            "{}",
            report.text
        );
        assert!(!report.text.contains("does not resolve"), "{}", report.text);
        assert_eq!(status_of(&root, "2026-11-27-priv"), "status = \"unknown\"");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn other_hub_answers_and_transport_errors_are_noted() {
        let root = archive(
            "errors",
            &[(
                "2026-11-27-e",
                record_text(
                    "2026-11-27-e",
                    "owner/name",
                    "unknown",
                    "2026-11-27",
                    "https://example.org/a",
                ),
            )],
        );
        let fetch = Canned::new(vec![("https://example.org/", 200, "page")])
            .with_error(Canned::failing("https://huggingface.co/", "timed out"));
        let report = run(&fetch, &root, today(), None, Pacing::NONE, Scope::All).unwrap();
        assert!(
            report
                .text
                .contains("could not check owner/name (timed out)"),
            "{}",
            report.text
        );
        let server = Canned::new(vec![
            ("https://example.org/", 200, "page"),
            ("https://huggingface.co/", 503, "down"),
        ]);
        let report = run(&server, &root, today(), None, Pacing::NONE, Scope::All).unwrap();
        assert!(report
            .text
            .contains("could not check owner/name (HTTP 503)"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_dead_source_is_reported_and_an_unreachable_one_too() {
        let root = archive(
            "dead",
            &[(
                "2026-11-27-d",
                record_text(
                    "2026-11-27-d",
                    "owner/name",
                    "live",
                    "2026-12-25",
                    "https://example.org/dead",
                ),
            )],
        );
        let fetch = Canned::new(vec![
            ("https://example.org/dead", 404, "no"),
            ("https://huggingface.co/", 200, "{}"),
        ]);
        let report = run(&fetch, &root, today(), None, Pacing::NONE, Scope::All).unwrap();
        assert!(
            report.text.contains("sources that do not resolve: 1"),
            "{}",
            report.text
        );
        assert!(report.text.contains("HTTP 404"));
        let unreachable = Canned::new(vec![("https://huggingface.co/", 200, "{}")])
            .with_error(Canned::failing("https://example.org/", "reset by peer"));
        let report = run(&unreachable, &root, today(), None, Pacing::NONE, Scope::All).unwrap();
        assert!(report.text.contains("could not be reached (reset by peer)"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_rate_limited_source_is_retried_once_and_then_noted_not_listed_as_dead() {
        let root = archive(
            "rate-limited",
            &[(
                "2026-11-27-r",
                record_text(
                    "2026-11-27-r",
                    "owner/name",
                    "live",
                    "2026-12-25",
                    "https://example.org/a",
                ),
            )],
        );
        let fetch = Canned::new(vec![
            ("https://example.org/", 429, "slow down"),
            ("https://huggingface.co/", 200, "{}"),
        ]);
        let report = run(&fetch, &root, today(), None, Pacing::NONE, Scope::All).unwrap();
        assert!(
            report.text.contains("sources that do not resolve: 0"),
            "{}",
            report.text
        );
        assert!(
            report.text.contains("could not check source (HTTP 429)"),
            "{}",
            report.text
        );
        let source_requests = fetch
            .requests
            .borrow()
            .iter()
            .filter(|(u, _)| u.starts_with("https://example.org/"))
            .count();
        assert_eq!(source_requests, 2, "one retry after the 429");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_server_error_on_the_hub_is_noted_and_the_status_is_kept() {
        let root = archive(
            "hub-5xx",
            &[(
                "2026-11-27-h",
                record_text(
                    "2026-11-27-h",
                    "owner/name",
                    "live",
                    "2026-12-25",
                    "https://example.org/a",
                ),
            )],
        );
        let fetch = Canned::new(vec![
            ("https://example.org/", 200, "page"),
            ("https://huggingface.co/", 500, "oops"),
        ]);
        let report = run(&fetch, &root, today(), None, Pacing::NONE, Scope::All).unwrap();
        assert!(
            report
                .text
                .contains("could not check owner/name (HTTP 500)"),
            "{}",
            report.text
        );
        assert_eq!(status_of(&root, "2026-11-27-h"), "status = \"live\"");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_unchanged_record_is_not_rewritten() {
        let root = archive(
            "same",
            &[(
                "2026-11-27-s",
                record_text(
                    "2026-11-27-s",
                    "owner/name",
                    "live",
                    "2026-12-25",
                    "https://example.org/a",
                ),
            )],
        );
        let fetch = Canned::new(vec![
            ("https://example.org/", 200, "page"),
            ("https://huggingface.co/", 200, "{}"),
        ]);
        let report = run(&fetch, &root, today(), None, Pacing::NONE, Scope::All).unwrap();
        assert!(report.text.contains("status lines rewritten: 0"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_record_with_no_hugging_face_subject_is_only_source_checked() {
        let text = record_text(
            "2026-11-27-n",
            "owner/name",
            "unknown",
            "2026-11-27",
            "https://example.org/a",
        )
        .replace("hub = \"huggingface\"", "hub = \"other\"");
        let root = archive("nohub", &[("2026-11-27-n", text)]);
        let fetch = Canned::new(vec![("https://example.org/", 200, "page")]);
        let report = run(&fetch, &root, today(), None, Pacing::NONE, Scope::All).unwrap();
        assert!(report.text.contains("status lines rewritten: 0"));
        assert!(fetch
            .requests
            .borrow()
            .iter()
            .all(|(u, _)| !u.contains("huggingface")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_missing_status_line_is_an_error_naming_the_file() {
        let text = record_text(
            "2026-11-27-m",
            "owner/name",
            "unknown",
            "2026-11-27",
            "https://example.org/a",
        )
        .replace("status = \"unknown\"\n", "");
        assert!(set_header_value(&text, "status", "\"live\"")
            .unwrap_err()
            .contains("no 'status' line"));
    }

    #[test]
    fn only_header_lines_are_rewritten() {
        let text = "+++\nstatus = \"unknown\"\n+++\n\n## Summary\nstatus = \"body line\"\n";
        let out = set_header_value(text, "status", "\"live\"").unwrap();
        assert!(out.contains("+++\nstatus = \"live\"\n+++\n"));
        assert!(out.contains("status = \"body line\""));
        assert!(set_header_value("no header", "status", "\"x\"").is_err());
    }
}

/// Tests for the daily buckets and the scope of a run.
#[cfg(test)]
mod bucket_tests {
    use super::*;
    use crate::record::{self, tests::GOOD};

    fn record(id: &str, status: &str) -> Record {
        let mut record = record::parse(GOOD).unwrap();
        record.id = id.into();
        record.status = status.into();
        record
    }

    fn day(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    #[test]
    fn an_active_record_is_due_on_exactly_one_day_of_seven() {
        for n in 0..200 {
            let rec = record(&format!("2026-11-27-r{n:04}"), "live");
            let start = day("2026-12-01");
            let due_days = (0..7i64)
                .filter(|offset| due_on(&rec, start.minus_days(-*offset)))
                .count();
            assert_eq!(due_days, 1, "{}", rec.id);
        }
    }

    #[test]
    fn a_removed_record_is_due_once_in_four_weeks() {
        for n in 0..50 {
            let rec = record(&format!("2026-11-27-gone{n:04}"), "removed");
            let start = day("2026-12-01");
            let due_days = (0..28i64)
                .filter(|offset| due_on(&rec, start.minus_days(-*offset)))
                .count();
            assert_eq!(due_days, 1, "{}", rec.id);
        }
    }

    #[test]
    fn buckets_differ_in_size_by_under_five_percent() {
        let mut sizes = [0i64; BUCKETS as usize];
        let total = 70_000;
        for n in 0..total {
            sizes[bucket(&format!("2026-11-27-r{n:06}")) as usize] += 1;
        }
        let mean = total / BUCKETS;
        let spread = sizes.iter().max().unwrap() - sizes.iter().min().unwrap();
        assert!(spread * 100 < mean * 5, "{sizes:?}");
        assert_eq!(sizes.iter().sum::<i64>(), total);
    }

    #[test]
    fn the_bucket_of_an_id_and_of_a_day_are_fixed() {
        assert_eq!(bucket("2026-11-27-example"), PINNED_BUCKET);
        assert_eq!(bucket("2026-11-27-example"), bucket("2026-11-27-example"));
        assert_eq!(day_bucket(day("2026-12-25")), 1);
        assert_eq!(day_bucket(day("2026-12-26")), 2);
    }

    /// The bucket of `2026-11-27-example`, pinned so a change to the hash is caught.
    const PINNED_BUCKET: i64 = 2;

    #[test]
    fn a_scoped_run_checks_only_the_bucket_and_reports_its_size() {
        let dir = std::env::temp_dir().join(format!("mti-bucket-run-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("taxonomy")).unwrap();
        fs::create_dir_all(dir.join("records/2026-11")).unwrap();
        fs::copy(
            concat!(env!("CARGO_MANIFEST_DIR"), "/taxonomy/categories.toml"),
            dir.join("taxonomy/categories.toml"),
        )
        .unwrap();
        fs::write(
            dir.join("README.md"),
            "<!-- BEGIN:generated -->\n<!-- END:generated -->\n",
        )
        .unwrap();
        for n in 0..40 {
            let id = format!("2026-11-27-s{n:03}");
            fs::write(
                dir.join("records/2026-11").join(format!("{id}.md")),
                GOOD.replace("2026-11-27-example", &id),
            )
            .unwrap();
        }
        let today = day("2026-12-25");
        let canned = crate::collect::fetch::canned::Canned::new(vec![]);
        let all = run(&canned, &dir, today, None, Pacing::NONE, Scope::All).unwrap();
        assert!(
            all.text.contains("every bucket holds 40 of 40 records"),
            "{}",
            all.text
        );
        let scoped = run(
            &canned,
            &dir,
            today,
            None,
            Pacing::NONE,
            Scope::Today { limit: Some(3) },
        )
        .unwrap();
        let due = (0..40)
            .filter(|n| due_on(&record(&format!("2026-11-27-s{n:03}"), "live"), today))
            .count();
        assert!(
            scoped.text.contains(&format!(
                "bucket {} of 7 holds {due} of 40 records; {} checked",
                day_bucket(today),
                due.min(3)
            )),
            "{}",
            scoped.text
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(test)]
mod restate_tests {
    use super::*;
    use crate::generate::tests::sample;

    #[test]
    fn a_status_change_rewrites_the_line_and_dates_the_change() {
        let mut before = sample();
        before.status = "live".into();
        let overrides = Overrides::default();
        generate::apply(&mut before, &overrides);
        let text = generate::render(&before);
        let day = Date::parse("2026-12-30").unwrap();

        let same = record::parse(&restate(&text, "live", day, &overrides).unwrap()).unwrap();
        assert_eq!(
            (same.status_checked, same.modified_at.is_none()),
            (day, true)
        );

        let gone = record::parse(&restate(&text, "removed", day, &overrides).unwrap()).unwrap();
        assert_eq!(gone.removed, Some(day));
        assert_eq!(gone.modified_at.map(|at| at.day), Some(day));
        assert!(gone.public_line.ends_with("has since been removed."));

        let back = restate(&generate::render(&sample()), "disabled", day, &overrides).unwrap();
        assert!(record::parse(&back).unwrap().removed.is_none());
        assert!(restate("x", "live", day, &overrides).is_err());
    }
}
