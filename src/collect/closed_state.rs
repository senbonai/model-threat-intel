//! The state file for the closed repositories: one entry per repository, kept
//! sorted by repository id, written by atomic rename so a crash never leaves a
//! half written file. Seeding reads the archive's audit tickets, which name
//! every repository that could not be tested.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{json, Value};

use super::closed::{REASON_GATED, REASON_NOT_FOUND, REASON_NO_FILES, REASON_REFUSED};
use super::schedule;
use crate::date::Date;

/// The format line every state file starts with. A change to the layout bumps it.
pub const FORMAT: &str = "mti-recheck-closed/1";

/// The format the archive's audit tickets are written in.
const TICKETS_FORMAT: &str = "mti-ticket/2";

/// Why a repository could not be tested when it was first found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    GatedManual,
    GatedAuto,
    Disabled,
    Unauthorised,
}

impl Reason {
    pub fn as_str(self) -> &'static str {
        match self {
            Reason::GatedManual => "gated-manual",
            Reason::GatedAuto => "gated-auto",
            Reason::Disabled => "disabled",
            Reason::Unauthorised => "unauthorised",
        }
    }

    pub fn parse(text: &str) -> Result<Reason, String> {
        match text {
            "gated-manual" => Ok(Reason::GatedManual),
            "gated-auto" => Ok(Reason::GatedAuto),
            "disabled" => Ok(Reason::Disabled),
            "unauthorised" => Ok(Reason::Unauthorised),
            other => Err(format!("'{other}' is not a known reason for being closed")),
        }
    }
}

/// Where a repository stands in the schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Seeded and not yet probed.
    NotChecked,
    /// The last probe found it closed.
    StillClosed,
    /// The last probe could not tell. It is retried the next day.
    Unknown,
    /// A probe found it open. It waits for its scan and has left the schedule.
    Open,
    /// It was open and its scan hook succeeded. It has left the schedule.
    Scanned,
    /// Its metadata names a file that is not safe to ask about. It has left
    /// the schedule, and nothing is requested for it again.
    Skipped,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::NotChecked => "not-checked",
            Status::StillClosed => "still-closed",
            Status::Unknown => "unknown",
            Status::Open => "open",
            Status::Scanned => "scanned",
            Status::Skipped => "skipped",
        }
    }

    pub fn parse(text: &str) -> Result<Status, String> {
        match text {
            "not-checked" => Ok(Status::NotChecked),
            "still-closed" => Ok(Status::StillClosed),
            "unknown" => Ok(Status::Unknown),
            "open" => Ok(Status::Open),
            "scanned" => Ok(Status::Scanned),
            "skipped" => Ok(Status::Skipped),
            other => Err(format!("'{other}' is not a known status")),
        }
    }

    /// Whether a repository with this status is still on the schedule.
    pub fn is_scheduled(self) -> bool {
        matches!(
            self,
            Status::NotChecked | Status::StillClosed | Status::Unknown
        )
    }
}

/// One closed repository and its place in the schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub repo: String,
    pub reason: Reason,
    pub first_closed: Date,
    pub checks_done: u32,
    pub last_checked: Option<Date>,
    /// `None` exactly when the status has left the schedule.
    pub next_due: Option<Date>,
    pub status: Status,
    /// Why a closed repository is still closed. `None` for every other status.
    pub last_reason: Option<String>,
    /// The archive categories of the repository, sorted. Every entry has at least one.
    pub categories: Vec<String>,
}

/// The whole state file, with its entries sorted by repository id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    pub entries: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    format: String,
    entries: Vec<StoredEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredEntry {
    repo: String,
    reason_closed: String,
    first_closed: String,
    checks_done: u32,
    last_checked: Option<String>,
    next_due: Option<String>,
    last_status: String,
    last_reason: Option<String>,
    #[serde(default)]
    categories: Vec<String>,
}

/// Whether a text is a Hugging Face repository id: `name` or `owner/name`,
/// with letters, digits, dots, hyphens and underscores and no dot segments.
pub fn valid_repo(repo: &str) -> bool {
    let parts: Vec<&str> = repo.split('/').collect();
    (1..=2).contains(&parts.len())
        && parts.iter().all(|part| {
            !part.is_empty()
                && part != &"."
                && part != &".."
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
        })
}

impl Entry {
    /// Checks that the schedule fields agree with the status.
    fn check(&self) -> Result<(), String> {
        if !valid_repo(&self.repo) {
            return Err(format!(
                "'{}' is not a Hugging Face repository id",
                self.repo
            ));
        }
        if let Some(reason) = &self.last_reason {
            if self.status != Status::StillClosed {
                return Err(format!(
                    "status '{}' keeps no reason; only a closed repository does",
                    self.status.as_str()
                ));
            }
            let known = [
                REASON_REFUSED,
                REASON_GATED,
                REASON_NOT_FOUND,
                REASON_NO_FILES,
            ];
            if !known.contains(&reason.as_str()) {
                return Err(format!(
                    "'{reason}' is not a known reason for a closed repository"
                ));
            }
        }
        if self.categories.is_empty() {
            return Err(format!(
                "'{}' has no archive category; seed the state file again",
                self.repo
            ));
        }
        if let Some(bad) = self.categories.iter().find(|c| !valid_category(c)) {
            return Err(format!("'{bad}' is not an archive category id"));
        }
        if self.next_due.is_some() != self.status.is_scheduled() {
            return Err(format!(
                "status '{}' and the next due date disagree",
                self.status.as_str()
            ));
        }
        let needs_check_date = matches!(self.status, Status::Open | Status::Scanned);
        if needs_check_date && self.last_checked.is_none() {
            return Err(format!(
                "status '{}' has no date of the check that found it",
                self.status.as_str()
            ));
        }
        Ok(())
    }

    fn from_stored(stored: StoredEntry) -> Result<Entry, String> {
        let repo = stored.repo.clone();
        let entry = (|| -> Result<Entry, String> {
            let entry = Entry {
                repo: stored.repo,
                reason: Reason::parse(&stored.reason_closed)?,
                first_closed: Date::parse(&stored.first_closed)?,
                checks_done: stored.checks_done,
                last_checked: parse_optional_date(stored.last_checked.as_deref())?,
                next_due: parse_optional_date(stored.next_due.as_deref())?,
                status: Status::parse(&stored.last_status)?,
                last_reason: stored.last_reason.clone(),
                categories: stored.categories.clone(),
            };
            entry.check()?;
            Ok(entry)
        })();
        entry.map_err(|reason| format!("{repo}: {reason}"))
    }

    fn to_json(&self) -> Value {
        json!({
            "repo": &self.repo,
            "reason_closed": self.reason.as_str(),
            "first_closed": self.first_closed.to_string(),
            "checks_done": self.checks_done,
            "last_checked": self.last_checked.map(|d| d.to_string()),
            "next_due": self.next_due.map(|d| d.to_string()),
            "last_status": self.status.as_str(),
            "last_reason": &self.last_reason,
            "categories": &self.categories,
        })
    }
}

fn parse_optional_date(text: Option<&str>) -> Result<Option<Date>, String> {
    text.map(Date::parse).transpose()
}

/// Reads a state file. A missing, unreadable or malformed file is an error that
/// names the file, and so is a repository listed twice.
pub fn load(path: &Path) -> Result<State, String> {
    let text = fs::read_to_string(path).map_err(|e| {
        format!(
            "cannot read the state file {}: {e}; seed it with 'recheck-closed seed' first",
            path.display()
        )
    })?;
    let stored: Stored = serde_json::from_str(&text)
        .map_err(|e| format!("the state file {} is not valid: {e}", path.display()))?;
    if stored.format != FORMAT {
        return Err(format!(
            "the state file {} has format '{}', not '{FORMAT}'",
            path.display(),
            stored.format
        ));
    }
    let mut entries = Vec::with_capacity(stored.entries.len());
    for entry in stored.entries {
        entries.push(
            Entry::from_stored(entry).map_err(|reason| format!("{}: {reason}", path.display()))?,
        );
    }
    entries.sort_by(|a, b| a.repo.cmp(&b.repo));
    if let Some(pair) = entries.windows(2).find(|pair| pair[0].repo == pair[1].repo) {
        return Err(format!(
            "{}: {} is listed twice",
            path.display(),
            pair[0].repo
        ));
    }
    Ok(State { entries })
}

/// Writes the state file, sorted by repository id, by atomic rename.
pub fn save(path: &Path, state: &State) -> Result<(), String> {
    let mut entries: Vec<&Entry> = state.entries.iter().collect();
    entries.sort_by(|a, b| a.repo.cmp(&b.repo));
    let listed: Vec<Value> = entries.iter().map(|e| e.to_json()).collect();
    let document = json!({"format": FORMAT, "entries": listed});
    write_atomic(path, &format!("{document:#}\n"))
}

/// Writes a file through a sibling temporary file and a rename, so a reader
/// sees either the old file or the new one.
pub fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let name = path
        .file_name()
        .ok_or_else(|| format!("{} is not a file path", path.display()))?;
    let mut temporary_name = name.to_os_string();
    temporary_name.push(".tmp");
    let temporary = path.with_file_name(temporary_name);
    let written = fs::File::create(&temporary).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        file.sync_all()
    });
    written.map_err(|e| format!("cannot write {}: {e}", temporary.display()))?;
    fs::rename(&temporary, path).map_err(|e| {
        format!(
            "cannot move {} into place at {}: {e}",
            temporary.display(),
            path.display()
        )
    })
}

/// The store behind the closed recheck. The run asks it which entries fall due, updates
/// each entry it checked, and commits the updates together. The state file is the first
/// store. A database store follows only when the entries pass 50,000 (matrix 126).
pub trait RecheckState {
    /// The entries whose check falls on or before `today`, in repository order.
    fn due(&self, today: Date) -> Vec<Entry>;
    /// Every entry, in repository order.
    fn entries(&self) -> Vec<Entry>;
    /// Replaces the entry for the same repository. A repository the store does not hold is an error.
    fn update(&mut self, entry: Entry) -> Result<(), String>;
    /// Makes every update durable.
    fn commit(&mut self) -> Result<(), String>;
}

/// The state file as a store. Updates are held in memory until `commit` writes the file.
pub struct JsonState {
    path: PathBuf,
    state: State,
}

impl JsonState {
    /// Opens the state file at `path`, with the same checks as [`load`].
    pub fn open(path: &Path) -> Result<JsonState, String> {
        Ok(JsonState {
            path: path.to_path_buf(),
            state: load(path)?,
        })
    }
}

impl RecheckState for JsonState {
    fn due(&self, today: Date) -> Vec<Entry> {
        self.state
            .entries
            .iter()
            .filter(|e| e.next_due.is_some_and(|due| due <= today))
            .cloned()
            .collect()
    }

    fn entries(&self) -> Vec<Entry> {
        self.state.entries.clone()
    }

    fn update(&mut self, entry: Entry) -> Result<(), String> {
        match self.state.entries.iter_mut().find(|e| e.repo == entry.repo) {
            Some(slot) => {
                *slot = entry;
                Ok(())
            }
            None => Err(format!(
                "{} is not in the state file {}",
                entry.repo,
                self.path.display()
            )),
        }
    }

    fn commit(&mut self) -> Result<(), String> {
        save(&self.path, &self.state)
    }
}

/// Builds the first state from the audit tickets: one entry for each closed
/// repository, every one first found closed on `on` and due its first check
/// a week later.
pub fn seed_from_tickets(text: &str, on: Date) -> Result<State, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("the tickets are not valid JSON: {e}"))?;
    let format = value.get("format").and_then(|f| f.as_str()).unwrap_or("");
    if format != TICKETS_FORMAT {
        return Err(format!(
            "the tickets have format '{format}', not '{TICKETS_FORMAT}'"
        ));
    }
    let tickets = value
        .get("tickets")
        .and_then(|t| t.as_array())
        .ok_or_else(|| "the tickets have no 'tickets' list".to_string())?;
    let mut entries: Vec<Entry> = Vec::with_capacity(tickets.len());
    for ticket in tickets {
        let entry = seed_entry(ticket, on)?;
        entries.push(entry);
    }
    entries.sort_by(|a, b| a.repo.cmp(&b.repo));
    if let Some(pair) = entries.windows(2).find(|pair| pair[0].repo == pair[1].repo) {
        return Err(format!("{} has two tickets", pair[0].repo));
    }
    Ok(State { entries })
}

/// Whether a text is an archive category id such as `MT-EXEC-DESERIALISE`.
fn valid_category(text: &str) -> bool {
    text.strip_prefix("MT-").is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-')
    })
}

/// The categories a seed ticket names for its repository: at least one, all category ids.
fn categories_of(ticket: &Value, subject: &str) -> Result<Vec<String>, String> {
    let list = ticket
        .get("categories")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{subject}: a ticket has no 'categories' list"))?;
    let mut out = Vec::new();
    for item in list {
        match item.as_str() {
            Some(text) if valid_category(text) => out.push(text.to_string()),
            _ => return Err(format!("{subject}: '{item}' is not an MT category id")),
        }
    }
    if out.is_empty() {
        return Err(format!("{subject}: its 'categories' list is empty"));
    }
    out.sort();
    out.dedup();
    Ok(out)
}

fn seed_entry(ticket: &serde_json::Value, on: Date) -> Result<Entry, String> {
    let text = |field: &str| -> Result<&str, String> {
        ticket
            .get(field)
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("a ticket has no '{field}' text"))
    };
    if text("source")? != "archive" {
        return Err(format!(
            "a ticket from '{}' is not an archive ticket",
            text("source")?
        ));
    }
    let subject = text("subject")?;
    let reason = match text("kind")? {
        "gated_model" => {
            let why = text("reason")?;
            if why.contains("(manual access)") {
                Reason::GatedManual
            } else if why.contains("(auto access)") {
                Reason::GatedAuto
            } else {
                return Err(format!("{subject}: the gate type is not in its reason"));
            }
        }
        "disabled" => Reason::Disabled,
        "unauthorised" => Reason::Unauthorised,
        other => {
            return Err(format!(
                "{subject}: a ticket of kind '{other}' is not a closed repository"
            ))
        }
    };
    if !valid_repo(subject) {
        return Err(format!("'{subject}' is not a Hugging Face repository id"));
    }
    let categories = categories_of(ticket, subject)?;
    Ok(Entry {
        repo: subject.to_string(),
        reason,
        first_closed: on,
        checks_done: 0,
        last_checked: None,
        next_due: Some(schedule::next_due(on, 0)?),
        status: Status::NotChecked,
        last_reason: None,
        categories,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn day(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("mti-closed-state-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn entry(repo: &str, status: Status, next_due: Option<&str>) -> Entry {
        Entry {
            repo: repo.to_string(),
            reason: Reason::GatedManual,
            first_closed: day("2026-12-25"),
            checks_done: 0,
            last_checked: None,
            next_due: next_due.map(day),
            status,
            last_reason: None,
            categories: vec!["MT-EXEC-DESERIALISE".to_string()],
        }
    }

    const TICKETS: &str = r#"{
  "format": "mti-ticket/2",
  "run_date": "2026-12-25",
  "source": "archive",
  "tickets": [
    {"source": "archive", "kind": "gated_model", "subject": "zed/gated-b", "categories": ["MT-EXEC-DESERIALISE"], "priority": "low", "reason": "repo is gated on the Hub (manual access); request access to scan it; referenced by 1 archive record"},
    {"source": "archive", "kind": "gated_model", "subject": "acme/gated-a", "categories": ["MT-EXEC-DESERIALISE"], "priority": "low", "reason": "repo is gated on the Hub (auto access); request access to scan it; referenced by 2 archive records"},
    {"source": "archive", "kind": "disabled", "subject": "acme/off", "categories": ["MT-EXEC-DESERIALISE"], "priority": "low", "reason": "repo is disabled on the Hub; it cannot be fetched; referenced by 1 archive record"},
    {"source": "archive", "kind": "unauthorised", "subject": "acme/refused", "categories": ["MT-EXEC-DESERIALISE"], "priority": "low", "reason": "Hub returns HTTP 401 for this repo; access needed to scan it; referenced by 1 archive record"}
  ]
}"#;

    #[test]
    fn reasons_and_statuses_round_trip() {
        for reason in [
            Reason::GatedManual,
            Reason::GatedAuto,
            Reason::Disabled,
            Reason::Unauthorised,
        ] {
            assert_eq!(Reason::parse(reason.as_str()).unwrap(), reason);
        }
        for status in [
            Status::NotChecked,
            Status::StillClosed,
            Status::Unknown,
            Status::Open,
            Status::Scanned,
            Status::Skipped,
        ] {
            assert_eq!(Status::parse(status.as_str()).unwrap(), status);
        }
        assert!(Reason::parse("bored")
            .unwrap_err()
            .contains("not a known reason"));
        assert!(Status::parse("maybe")
            .unwrap_err()
            .contains("not a known status"));
    }

    #[test]
    fn only_scheduled_statuses_stay_on_the_schedule() {
        assert!(Status::NotChecked.is_scheduled());
        assert!(Status::StillClosed.is_scheduled());
        assert!(Status::Unknown.is_scheduled());
        assert!(!Status::Open.is_scheduled());
        assert!(!Status::Scanned.is_scheduled());
        assert!(!Status::Skipped.is_scheduled());
    }

    #[test]
    fn repository_ids_are_checked() {
        assert!(valid_repo("name"));
        assert!(valid_repo("owner/name"));
        assert!(valid_repo("0xmoose0xmoose0xmoose/rce-test-pickle-001"));
        assert!(valid_repo("a.b/c_d"));
        for bad in [
            "", "a/b/c", "/b", "a/", "a/..", "./b", "a b", "a?x", "a%2Fb", "a/b\n",
        ] {
            assert!(!valid_repo(bad), "{bad:?} should be refused");
        }
    }

    #[test]
    fn seeding_makes_one_entry_per_ticket_sorted_and_due_a_week_later() {
        let state = seed_from_tickets(TICKETS, day("2026-12-25")).unwrap();
        let repos: Vec<&str> = state.entries.iter().map(|e| e.repo.as_str()).collect();
        assert_eq!(
            repos,
            ["acme/gated-a", "acme/off", "acme/refused", "zed/gated-b"]
        );
        let by_repo = |repo: &str| state.entries.iter().find(|e| e.repo == repo).unwrap();
        assert_eq!(by_repo("acme/gated-a").reason, Reason::GatedAuto);
        assert_eq!(by_repo("zed/gated-b").reason, Reason::GatedManual);
        assert_eq!(by_repo("acme/off").reason, Reason::Disabled);
        assert_eq!(by_repo("acme/refused").reason, Reason::Unauthorised);
        for e in &state.entries {
            assert_eq!(e.status, Status::NotChecked);
            assert_eq!(e.checks_done, 0);
            assert_eq!(e.last_checked, None);
            assert_eq!(e.next_due, Some(day("2027-01-01")));
            assert_eq!(e.first_closed, day("2026-12-25"));
        }
    }

    #[test]
    fn seeding_refuses_what_it_cannot_read() {
        let on = day("2026-12-25");
        let wrong_format = TICKETS.replace("mti-ticket/2", "mti-ticket/1");
        assert!(seed_from_tickets(&wrong_format, on)
            .unwrap_err()
            .contains("format"));
        assert!(seed_from_tickets("{", on)
            .unwrap_err()
            .contains("not valid JSON"));
        assert!(seed_from_tickets("{\"format\":\"mti-ticket/2\"}", on)
            .unwrap_err()
            .contains("no 'tickets' list"));
        let other_source = TICKETS.replacen(
            "\"source\": \"archive\", \"kind\": \"disabled\"",
            "\"source\": \"collector\", \"kind\": \"disabled\"",
            1,
        );
        assert!(seed_from_tickets(&other_source, on)
            .unwrap_err()
            .contains("not an archive ticket"));
        let no_gate = TICKETS.replace("(manual access)", "(maybe)");
        assert!(seed_from_tickets(&no_gate, on)
            .unwrap_err()
            .contains("gate type"));
        let other_kind =
            TICKETS.replacen("\"kind\": \"disabled\"", "\"kind\": \"malicious_model\"", 1);
        assert!(seed_from_tickets(&other_kind, on)
            .unwrap_err()
            .contains("not a closed repository"));
        let bad_id = TICKETS.replace("acme/off", "acme/off?x");
        assert!(seed_from_tickets(&bad_id, on)
            .unwrap_err()
            .contains("not a Hugging Face"));
        let twice = TICKETS.replace("acme/off", "acme/gated-a");
        assert!(seed_from_tickets(&twice, on)
            .unwrap_err()
            .contains("has two tickets"));
        let no_source = TICKETS.replacen(
            "\"source\": \"archive\", \"kind\": \"disabled\"",
            "\"kind\": \"disabled\"",
            1,
        );
        assert!(seed_from_tickets(&no_source, on)
            .unwrap_err()
            .contains("no 'source' text"));
        let no_reason = TICKETS.replacen("\"reason\": \"repo is gated on the Hub (manual access); request access to scan it; referenced by 1 archive record\"", "\"x\": 1", 1);
        assert!(seed_from_tickets(&no_reason, on)
            .unwrap_err()
            .contains("no 'reason' text"));
    }

    #[test]
    fn a_state_round_trips_and_is_written_sorted() {
        let dir = scratch("round-trip");
        let path = dir.join("closed.json");
        let mut state = seed_from_tickets(TICKETS, day("2026-12-25")).unwrap();
        state.entries.reverse();
        save(&path, &state).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.entries[0].repo, "acme/gated-a");
        assert_eq!(loaded.entries.len(), 4);
        let first = fs::read_to_string(&path).unwrap();
        save(&path, &loaded).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), first, "idempotent");
        assert!(
            first.contains("\"format\": \"mti-recheck-closed/1\""),
            "{first}"
        );
        assert!(
            !dir.join("closed.json.tmp").exists(),
            "no temporary file is left"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_reason_is_kept_only_for_a_closed_repository_and_must_be_known() {
        let mut open = entry("acme/ok", Status::Open, None);
        open.last_checked = Some(day("2027-01-01"));
        open.last_reason = Some("gated".to_string());
        assert!(open.check().unwrap_err().contains("keeps no reason"));
        let mut closed = entry("acme/ok", Status::StillClosed, Some("2027-01-08"));
        closed.last_reason = Some("bored".to_string());
        assert!(closed.check().unwrap_err().contains("not a known reason"));
        for reason in ["refused", "gated", "not_found", "no_files"] {
            closed.last_reason = Some(reason.to_string());
            assert!(closed.check().is_ok(), "{reason} is a known reason");
        }
        let text =
            one_entry(",\"last_reason\":\"not_found\"").replace("not-checked", "still-closed");
        let loaded = load_text("reason-json", &text).unwrap();
        assert_eq!(loaded.entries[0].last_reason.as_deref(), Some("not_found"));
    }

    #[test]
    fn a_seed_ticket_names_its_categories_and_they_are_mt_ids() {
        let seed = |categories: &str| {
            let ticket = format!(
                r#"{{"source":"archive","kind":"disabled","subject":"acme/off","priority":"low","reason":"x"{categories}}}"#
            );
            seed_from_tickets(
                &format!(
                    r#"{{"format":"mti-ticket/2","run_date":"2026-12-25","source":"archive","tickets":[{ticket}]}}"#
                ),
                day("2026-12-25"),
            )
        };
        assert!(seed("").unwrap_err().contains("has no 'categories' list"));
        assert!(seed(r#","categories":[]"#)
            .unwrap_err()
            .contains("list is empty"));
        assert!(seed(r#","categories":["bored"]"#)
            .unwrap_err()
            .contains("is not an MT category id"));
        let state =
            seed(r#","categories":["MT-LAYER-CODE","MT-EXEC-DESERIALISE","MT-LAYER-CODE"]"#)
                .unwrap();
        assert_eq!(
            state.entries[0].categories,
            ["MT-EXEC-DESERIALISE", "MT-LAYER-CODE"]
        );
    }

    #[test]
    fn a_state_entry_needs_a_category_and_a_known_id() {
        let mut open = entry("acme/ok", Status::StillClosed, Some("2027-01-08"));
        open.categories.clear();
        assert!(open
            .check()
            .unwrap_err()
            .contains("has no archive category"));
        open.categories = vec!["bored".to_string()];
        assert!(open
            .check()
            .unwrap_err()
            .contains("is not an archive category id"));
    }

    #[test]
    fn a_missing_state_file_says_how_to_seed_it() {
        let dir = scratch("missing");
        let err = load(&dir.join("nope.json")).unwrap_err();
        assert!(err.contains("cannot read the state file"));
        assert!(err.contains("recheck-closed seed"));
        let _ = fs::remove_dir_all(&dir);
    }

    fn load_text(name: &str, text: &str) -> Result<State, String> {
        let dir = scratch(name);
        let path = dir.join("closed.json");
        fs::write(&path, text).unwrap();
        let result = load(&path);
        let _ = fs::remove_dir_all(&dir);
        result
    }

    fn one_entry(fields: &str) -> String {
        format!(
            "{{\"format\":\"{FORMAT}\",\"entries\":[{{\"repo\":\"acme/one\",\"reason_closed\":\"gated-manual\",\"first_closed\":\"2026-12-25\",\"checks_done\":0,\"last_checked\":null,\"next_due\":\"2027-01-01\",\"last_status\":\"not-checked\",\"categories\":[\"MT-EXEC-DESERIALISE\"]{fields}}}]}}"
        )
    }

    #[test]
    fn a_well_formed_entry_loads() {
        let state = load_text("ok", &one_entry("")).unwrap();
        assert_eq!(state.entries[0].next_due, Some(day("2027-01-01")));
    }

    #[test]
    fn malformed_state_files_are_refused_with_a_reason() {
        assert!(load_text("json", "{").unwrap_err().contains("is not valid"));
        assert!(
            load_text("format", "{\"format\":\"other/1\",\"entries\":[]}")
                .unwrap_err()
                .contains("has format")
        );
        assert!(load_text("extra", &one_entry(",\"extra\":1"))
            .unwrap_err()
            .contains("is not valid"));
        let bad_reason = one_entry("").replace("gated-manual", "bored");
        assert!(load_text("reason", &bad_reason)
            .unwrap_err()
            .contains("acme/one: 'bored' is not a known reason"));
        let bad_status = one_entry("").replace("not-checked", "maybe");
        assert!(load_text("status", &bad_status)
            .unwrap_err()
            .contains("is not a known status"));
        let bad_date = one_entry("").replace("2026-12-25", "2026-02-30");
        assert!(load_text("date", &bad_date)
            .unwrap_err()
            .contains("does not exist"));
        let bad_last = one_entry("").replace("\"last_checked\":null", "\"last_checked\":\"nope\"");
        assert!(load_text("last", &bad_last)
            .unwrap_err()
            .contains("not a date"));
        let bad_next =
            one_entry("").replace("\"next_due\":\"2027-01-01\"", "\"next_due\":\"soon\"");
        assert!(load_text("next", &bad_next)
            .unwrap_err()
            .contains("not a date"));
        let bad_id = one_entry("").replace("acme/one", "acme/one?x");
        assert!(load_text("id", &bad_id)
            .unwrap_err()
            .contains("not a Hugging Face"));
        let open_but_scheduled = one_entry("").replace("not-checked", "open");
        assert!(load_text("open", &open_but_scheduled)
            .unwrap_err()
            .contains("disagree"));
        let open_without_date = one_entry("")
            .replace("\"next_due\":\"2027-01-01\"", "\"next_due\":null")
            .replace("not-checked", "open");
        assert!(load_text("opendate", &open_without_date)
            .unwrap_err()
            .contains("no date of the check"));
        let twice = format!(
            "{{\"format\":\"{FORMAT}\",\"entries\":[{a},{a}]}}",
            a = one_entry("")
                .split_once("\"entries\":[")
                .unwrap()
                .1
                .strip_suffix("]}")
                .unwrap()
        );
        assert!(load_text("twice", &twice)
            .unwrap_err()
            .contains("listed twice"));
    }

    #[test]
    fn a_state_file_path_with_no_name_is_refused() {
        let state = State { entries: vec![] };
        assert!(save(Path::new("/"), &state)
            .unwrap_err()
            .contains("not a file path"));
        assert!(write_atomic(Path::new("/"), "x")
            .unwrap_err()
            .contains("not a file path"));
    }

    #[test]
    fn a_write_into_a_missing_folder_names_the_file() {
        let dir = scratch("nofolder");
        let path = dir.join("missing").join("closed.json");
        let err = write_atomic(&path, "x").unwrap_err();
        assert!(err.contains("cannot write"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_rename_that_fails_names_both_files() {
        let dir = scratch("rename");
        let target = dir.join("closed.json");
        fs::create_dir_all(&target).unwrap();
        let err = write_atomic(&target, "x").unwrap_err();
        assert!(err.contains("cannot move"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_entry_json_reads_back_to_the_same_entry() {
        let original = entry("acme/ok", Status::NotChecked, Some("2027-01-01"));
        let value = original.to_json();
        let stored: StoredEntry = serde_json::from_value(value).unwrap();
        assert_eq!(Entry::from_stored(stored).unwrap(), original);
    }

    #[test]
    fn the_check_refuses_disagreeing_fields_directly() {
        let mut scanned = entry("acme/ok", Status::Scanned, None);
        assert!(
            scanned.check().is_err(),
            "a scanned entry needs its check date"
        );
        scanned.last_checked = Some(day("2027-01-01"));
        assert!(scanned.check().is_ok());
        assert!(entry("acme/ok", Status::Open, Some("2027-01-01"))
            .check()
            .is_err());
        assert!(entry("acme/ok", Status::StillClosed, None).check().is_err());
    }
}

#[cfg(test)]
mod store_tests {
    use super::*;
    use std::fs;

    fn day(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    fn entry(repo: &str, due: Option<&str>) -> Entry {
        Entry {
            repo: repo.to_string(),
            reason: Reason::GatedAuto,
            first_closed: day("2026-12-25"),
            checks_done: 0,
            last_checked: if due.is_some() {
                None
            } else {
                Some(day("2027-01-01"))
            },
            next_due: due.map(day),
            status: if due.is_some() {
                Status::NotChecked
            } else {
                Status::Scanned
            },
            last_reason: None,
            categories: vec!["MT-EXEC-DESERIALISE".to_string()],
        }
    }

    fn store(name: &str) -> (PathBuf, JsonState) {
        let dir = std::env::temp_dir().join(format!("mti-store-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("closed.json");
        let state = State {
            entries: vec![
                entry("acme/late", Some("2027-03-01")),
                entry("acme/due", Some("2027-01-01")),
                entry("acme/scanned", None),
            ],
        };
        save(&path, &state).unwrap();
        let opened = JsonState::open(&path).unwrap();
        (dir, opened)
    }

    #[test]
    fn due_lists_only_entries_on_or_before_the_day_in_repository_order() {
        let (dir, state) = store("due");
        let due: Vec<String> = state
            .due(day("2027-01-01"))
            .into_iter()
            .map(|e| e.repo)
            .collect();
        assert_eq!(due, ["acme/due"]);
        assert_eq!(state.entries().len(), 3);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn update_replaces_the_same_repository_and_refuses_an_unknown_one() {
        let (dir, mut state) = store("update");
        let mut changed = entry("acme/due", None);
        changed.status = Status::Open;
        state.update(changed.clone()).unwrap();
        assert_eq!(
            state.entries()[0],
            changed,
            "repository order puts acme/due first"
        );
        let reason = state.update(entry("acme/unknown", None)).unwrap_err();
        assert!(
            reason.starts_with("acme/unknown is not in the state file"),
            "{reason}"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn commit_writes_the_file_that_open_reads_back() {
        let (dir, mut state) = store("commit");
        let mut changed = entry("acme/due", None);
        changed.status = Status::Open;
        state.update(changed).unwrap();
        state.commit().unwrap();
        let reopened = JsonState::open(&dir.join("closed.json")).unwrap();
        assert_eq!(reopened.entries(), state.entries());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn open_reports_a_missing_state_file() {
        let dir = std::env::temp_dir().join(format!("mti-store-{}-missing", std::process::id()));
        let reason = JsonState::open(&dir.join("absent.json")).err().unwrap();
        assert!(reason.contains("cannot read the state file"), "{reason}");
    }
}
