//! The recheck for closed repositories. Each day it asks the Hub about the
//! repositories whose check falls due, with a HEAD request on one known file
//! made with the token's identity. It never downloads anything.
//!
//! An answer is one of three things. Open (a 2xx answer) means the token can
//! read the repository now, so it leaves the schedule and goes on the opened
//! list. Still closed (401 or 403) moves the schedule on. Anything else is
//! unknown: the schedule does not move and the repository is retried the next
//! day. A repository that opens is handed to a hook, the scan step, which runs
//! once per repository. Only a successful hook marks it scanned.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::closed_state::{self, Entry, Status};
use super::fetch::{Fetch, Reply};
use super::recheck::{paced, Pacing};
use super::schedule;
use crate::collect::Report;
use crate::date::Date;

/// The file asked about. Every Hugging Face repository the archive cites has one.
pub const PROBE_FILE: &str = ".gitattributes";

/// The format line of the opened list.
pub const OPENED_FORMAT: &str = "mti-recheck-opened/1";

/// How long a scan hook may run for one repository before it is stopped.
pub const HOOK_TIMEOUT: Duration = Duration::from_secs(6 * 60 * 60);

/// How often a running hook is looked at.
const POLL: Duration = Duration::from_millis(50);

/// Held by every test that writes a script or starts a process. Writing an
/// executable while another test forks can make its exec fail with "Text file
/// busy", so those tests run one at a time.
#[cfg(test)]
pub(crate) static SPAWN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// What one probe found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Open,
    StillClosed,
    /// The probe could not tell, with the reason for the report.
    Unknown(String),
}

/// The URL asked about for a repository.
pub fn probe_url(repo: &str) -> String {
    format!("https://huggingface.co/{repo}/resolve/main/{PROBE_FILE}")
}

/// Turns one answer into a verdict. A 2xx answer is open, 401 and 403 are
/// still closed, and every other answer is unknown with its reason.
pub fn classify(answer: Result<Reply, String>) -> Verdict {
    match answer {
        Ok(reply) => match reply.status {
            200..=299 => Verdict::Open,
            401 | 403 => Verdict::StillClosed,
            404 => Verdict::Unknown(
                "HTTP 404: the probe file is not in the repository, or the repository is gone"
                    .to_string(),
            ),
            429 => Verdict::Unknown("rate limited (HTTP 429)".to_string()),
            500..=599 => Verdict::Unknown(format!("server error (HTTP {})", reply.status)),
            other => Verdict::Unknown(format!("unexpected answer (HTTP {other})")),
        },
        Err(reason) => Verdict::Unknown(reason),
    }
}

/// One repository as the opened list and the hook see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedRepo {
    pub repo: String,
    pub reason_closed: String,
    pub first_closed: String,
    pub opened_on: String,
}

impl OpenedRepo {
    fn of(entry: &Entry) -> OpenedRepo {
        OpenedRepo {
            repo: entry.repo.clone(),
            reason_closed: entry.reason.as_str().to_string(),
            first_closed: entry.first_closed.to_string(),
            // An open entry always has its check date; the state file is refused otherwise.
            opened_on: entry.last_checked.unwrap_or(entry.first_closed).to_string(),
        }
    }

    /// The JSON object for this repository, as the opened list and the hook use it.
    pub fn json(&self) -> Value {
        json!({
            "repo": &self.repo,
            "reason_closed": &self.reason_closed,
            "first_closed": &self.first_closed,
            "opened_on": &self.opened_on,
        })
    }
}

/// The scan step. It gets one opened repository at a time.
pub trait Hook {
    fn run(&self, opened: &OpenedRepo) -> Result<(), String>;
}

/// Runs a program once per opened repository. The program gets the repository
/// id as its first argument and the repository's JSON object on standard
/// input. Exit status 0 means it succeeded. Its output goes to this process's
/// output, and it inherits the environment, so it can read the token itself.
pub struct ProgramHook {
    pub program: PathBuf,
    pub timeout: Duration,
}

impl Hook for ProgramHook {
    fn run(&self, opened: &OpenedRepo) -> Result<(), String> {
        let program = self.program.display().to_string();
        let body = opened.json().to_string();
        let mut child = Command::new(&self.program)
            .arg(&opened.repo)
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot start the hook {program}: {e}"))?;
        if let Some(mut stdin) = child.stdin.take() {
            if let Err(e) = feed(&mut stdin, &body) {
                return Err(abandon(
                    &mut child,
                    format!("cannot send {} to the hook: {e}", opened.repo),
                ));
            }
        }
        supervise(&mut child, self.timeout, &program)
    }
}

/// Writes the repository's JSON to the hook. A hook may exit without reading
/// its input, so a closed pipe is not an error here; its exit status decides.
fn feed(stdin: &mut dyn Write, body: &str) -> io::Result<()> {
    match stdin.write_all(body.as_bytes()) {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        other => other,
    }
}

/// The parts of a running hook that the runner uses. A child process has them;
/// tests give a fake that fails, so every failure path is checked.
trait Watched {
    fn poll(&mut self) -> io::Result<Option<ExitStatus>>;
    /// Stops the hook and reaps it.
    fn halt(&mut self) -> io::Result<()>;
}

impl Watched for Child {
    fn poll(&mut self) -> io::Result<Option<ExitStatus>> {
        self.try_wait()
    }

    fn halt(&mut self) -> io::Result<()> {
        self.kill()?;
        self.wait().map(|_| ())
    }
}

/// Waits for a hook to exit within its timeout. A hook that cannot be watched
/// or runs too long is stopped, and the reason says whether stopping worked.
fn supervise(child: &mut dyn Watched, timeout: Duration, program: &str) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    loop {
        match child.poll() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("the hook {program} exited with {status}")),
            Ok(None) if Instant::now() >= deadline => {
                return Err(abandon(
                    child,
                    format!(
                        "the hook {program} did not finish within {} seconds and was stopped",
                        timeout.as_secs()
                    ),
                ));
            }
            Ok(None) => thread::sleep(POLL),
            Err(e) => {
                return Err(abandon(
                    child,
                    format!("cannot wait for the hook {program}: {e}"),
                ));
            }
        }
    }
}

/// Stops a hook after a failure and returns the reason, with a note if the
/// hook could not be stopped either.
fn abandon(child: &mut dyn Watched, reason: String) -> String {
    match child.halt() {
        Ok(()) => reason,
        Err(e) => format!("{reason}; the hook could not be stopped either: {e}"),
    }
}

/// What one run needs: the state file, the opened list if one is wanted, the
/// day, and the token.
pub struct Options<'a> {
    pub state: &'a Path,
    pub opened: Option<&'a Path>,
    pub today: Date,
    pub token: &'a str,
}

#[derive(Default)]
struct Counts {
    due: usize,
    open: usize,
    still_closed: usize,
    unknown: usize,
    scanned: usize,
}

/// Probes the repositories due on or before the run day, updates their
/// schedule, writes the opened list and runs the hook for each repository
/// still waiting for its scan. The run exits 1 only when a hook fails.
pub fn run(
    fetch: &dyn Fetch,
    options: &Options,
    pacing: Pacing,
    hook: Option<&dyn Hook>,
) -> Result<Report, String> {
    if options.token.trim().is_empty() {
        return Err("the recheck needs a Hugging Face token, and the token is empty".to_string());
    }
    let mut state = closed_state::load(options.state)?;
    let mut counts = Counts::default();
    let mut lines = Vec::new();
    let mut opened_now = Vec::new();
    let tomorrow = Date::from_days_since_epoch(options.today.days_since_epoch() + 1);

    for entry in state.entries.iter_mut() {
        if !entry.next_due.is_some_and(|due| due <= options.today) {
            continue;
        }
        counts.due += 1;
        let url = probe_url(&entry.repo);
        let headers = [("Authorization", format!("Bearer {}", options.token))];
        let answer = paced(pacing, || fetch.head(&url, &headers));
        entry.last_checked = Some(options.today);
        match classify(answer) {
            Verdict::Open => {
                counts.open += 1;
                entry.status = Status::Open;
                entry.next_due = None;
                opened_now.push(entry.repo.clone());
            }
            Verdict::StillClosed => {
                counts.still_closed += 1;
                entry.checks_done = entry
                    .checks_done
                    .checked_add(1)
                    .ok_or_else(|| format!("{}: the check count is too large", entry.repo))?;
                entry.next_due = Some(schedule::next_due(entry.first_closed, entry.checks_done)?);
                entry.status = Status::StillClosed;
            }
            Verdict::Unknown(reason) => {
                counts.unknown += 1;
                entry.status = Status::Unknown;
                entry.next_due = Some(tomorrow);
                lines.push(format!(
                    "could not check {} ({reason}); it is retried tomorrow",
                    entry.repo
                ));
            }
        }
    }
    if counts.due > 0 {
        closed_state::save(options.state, &state)?;
    }

    if let Some(path) = options.opened {
        let pending: Vec<Value> = state
            .entries
            .iter()
            .filter(|e| e.status == Status::Open)
            .map(|e| OpenedRepo::of(e).json())
            .collect();
        let document = json!({
            "format": OPENED_FORMAT,
            "run_date": options.today.to_string(),
            "opened": pending,
        });
        closed_state::write_atomic(path, &format!("{document:#}\n"))?;
    }

    let mut failures = Vec::new();
    if let Some(hook) = hook {
        for index in 0..state.entries.len() {
            if state.entries[index].status != Status::Open {
                continue;
            }
            let opened = OpenedRepo::of(&state.entries[index]);
            match hook.run(&opened) {
                Ok(()) => {
                    let entry = &mut state.entries[index];
                    entry.status = Status::Scanned;
                    entry.next_due = None;
                    closed_state::save(options.state, &state)?;
                    counts.scanned += 1;
                }
                Err(reason) => {
                    failures.push(format!("the scan failed for {}: {reason}", opened.repo));
                }
            }
        }
    }

    let pending = state
        .entries
        .iter()
        .filter(|e| e.status == Status::Open)
        .count();
    let mut text = vec![
        format!(
            "recheck-closed: {} repositories in the state, {} due on or before {}",
            state.entries.len(),
            counts.due,
            options.today
        ),
        format!(
            "open: {}, still closed: {}, could not check: {} (retried tomorrow)",
            counts.open, counts.still_closed, counts.unknown
        ),
        format!("waiting for a scan: {pending}"),
    ];
    if let Some(path) = options.opened {
        text.push(format!(
            "opened list: {} ({pending} repositories)",
            path.display()
        ));
    }
    if hook.is_some() {
        text.push(format!(
            "scanned this run: {}, scan failures: {}",
            counts.scanned,
            failures.len()
        ));
    }
    text.extend(opened_now.iter().map(|repo| format!("  opened: {repo}")));
    text.extend(lines.iter().map(|line| format!("  {line}")));
    text.extend(failures.iter().map(|line| format!("  {line}")));
    Ok(Report {
        text: text.join("\n"),
        code: if failures.is_empty() { 0 } else { 1 },
    })
}

#[cfg(test)]
mod tests {
    use super::super::closed_state::State;
    use super::super::fetch::canned::Canned;
    use super::*;
    use std::cell::RefCell;
    use std::fs;

    const TOKEN: &str = "test-token";

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mti-closed-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn day(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    fn state_with(entries: &[(&str, Status, Option<&str>, u32)]) -> State {
        State {
            entries: entries
                .iter()
                .map(|(repo, status, due, done)| Entry {
                    repo: repo.to_string(),
                    reason: closed_state::Reason::GatedAuto,
                    first_closed: day("2026-12-25"),
                    checks_done: *done,
                    last_checked: None,
                    next_due: due.map(day),
                    status: *status,
                })
                .collect(),
        }
    }

    fn write_state(dir: &Path, state: &State) -> PathBuf {
        let path = dir.join("closed.json");
        closed_state::save(&path, state).unwrap();
        path
    }

    fn options<'a>(state: &'a Path, opened: Option<&'a Path>, today: &str) -> Options<'a> {
        Options {
            state,
            opened,
            today: day(today),
            token: TOKEN,
        }
    }

    fn opened_sample() -> OpenedRepo {
        OpenedRepo {
            repo: "acme/model".to_string(),
            reason_closed: "gated-manual".to_string(),
            first_closed: "2026-12-25".to_string(),
            opened_on: "2027-01-01".to_string(),
        }
    }

    /// Records the hook calls and accepts only the repositories it is given.
    struct Recording {
        accept: Vec<String>,
        seen: RefCell<Vec<OpenedRepo>>,
    }

    impl Hook for Recording {
        fn run(&self, opened: &OpenedRepo) -> Result<(), String> {
            self.seen.borrow_mut().push(opened.clone());
            if self.accept.contains(&opened.repo) {
                Ok(())
            } else {
                Err(format!("refused {}", opened.repo))
            }
        }
    }

    fn make_executable(path: &Path) {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(path).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions).unwrap();
    }

    fn script(dir: &Path, body: &str) -> PathBuf {
        let path = dir.join("hook.sh");
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        make_executable(&path);
        path
    }

    #[test]
    fn the_probe_asks_one_known_file_on_the_repository() {
        assert_eq!(
            probe_url("acme/model"),
            "https://huggingface.co/acme/model/resolve/main/.gitattributes"
        );
    }

    #[test]
    fn answers_are_classified_as_open_closed_or_unknown() {
        let reply = |status| {
            Ok(Reply {
                status,
                body: String::new(),
            })
        };
        assert_eq!(classify(reply(200)), Verdict::Open);
        assert_eq!(classify(reply(204)), Verdict::Open);
        assert_eq!(classify(reply(401)), Verdict::StillClosed);
        assert_eq!(classify(reply(403)), Verdict::StillClosed);
        assert!(matches!(classify(reply(404)), Verdict::Unknown(r) if r.contains("HTTP 404")));
        assert!(matches!(classify(reply(429)), Verdict::Unknown(r) if r.contains("HTTP 429")));
        assert!(matches!(classify(reply(503)), Verdict::Unknown(r) if r.contains("HTTP 503")));
        assert!(matches!(classify(reply(302)), Verdict::Unknown(r) if r.contains("HTTP 302")));
        assert_eq!(
            classify(Err("timed out".to_string())),
            Verdict::Unknown("timed out".to_string())
        );
    }

    #[test]
    fn a_still_closed_repository_moves_to_its_next_check() {
        let dir = scratch("closed");
        let state = state_with(&[("acme/gated", Status::NotChecked, Some("2027-01-01"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![(probe_url("acme/gated").as_str(), 401, "gated")]);
        let report = run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        assert_eq!(report.code, 0);
        assert!(
            report.text.contains("due on or before 2027-01-01"),
            "{}",
            report.text
        );
        assert!(report.text.contains("still closed: 1"), "{}", report.text);
        let after = closed_state::load(&path).unwrap();
        let e = &after.entries[0];
        assert_eq!(e.status, Status::StillClosed);
        assert_eq!(e.checks_done, 1);
        assert_eq!(e.last_checked, Some(day("2027-01-01")));
        assert_eq!(
            e.next_due,
            Some(day("2027-01-08")),
            "check 2 is two weeks after first closed"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_probe_is_a_head_with_the_token_and_only_due_repositories_are_asked() {
        let dir = scratch("head");
        let state = state_with(&[
            ("acme/gated", Status::NotChecked, Some("2027-01-01"), 0),
            ("acme/later", Status::StillClosed, Some("2027-02-01"), 3),
        ]);
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![(probe_url("acme/gated").as_str(), 403, "")]);
        run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        let requests = fetch.requests.borrow();
        assert_eq!(requests.len(), 1, "a repository not due is not asked about");
        assert_eq!(requests[0].0, probe_url("acme/gated"));
        assert_eq!(requests[0].1, vec!["Authorization".to_string()]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_repository_not_yet_due_is_left_alone_and_the_file_is_not_rewritten() {
        let dir = scratch("not-due");
        let state = state_with(&[("acme/later", Status::StillClosed, Some("2027-02-01"), 3)]);
        let path = write_state(&dir, &state);
        let before = fs::read_to_string(&path).unwrap();
        let fetch = Canned::new(vec![]);
        let report = run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        assert!(
            report.text.contains("0 due on or before"),
            "{}",
            report.text
        );
        assert!(fetch.requests.borrow().is_empty());
        assert_eq!(fs::read_to_string(&path).unwrap(), before);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_open_repository_leaves_the_schedule_and_joins_the_opened_list() {
        let dir = scratch("open");
        let state = state_with(&[("acme/open", Status::NotChecked, Some("2027-01-01"), 0)]);
        let path = write_state(&dir, &state);
        let opened_path = dir.join("opened.json");
        let fetch = Canned::new(vec![(probe_url("acme/open").as_str(), 200, "")]);
        let report = run(
            &fetch,
            &options(&path, Some(&opened_path), "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        assert!(report.text.contains("open: 1"), "{}", report.text);
        assert!(
            report.text.contains("  opened: acme/open"),
            "{}",
            report.text
        );
        assert!(
            report.text.contains("waiting for a scan: 1"),
            "{}",
            report.text
        );
        let after = closed_state::load(&path).unwrap();
        assert_eq!(after.entries[0].status, Status::Open);
        assert_eq!(after.entries[0].next_due, None);
        let opened = fs::read_to_string(&opened_path).unwrap();
        assert!(
            opened.contains("\"format\": \"mti-recheck-opened/1\""),
            "{opened}"
        );
        assert!(opened.contains("\"run_date\": \"2027-01-01\""));
        assert!(opened.contains("\"repo\": \"acme/open\""));
        assert!(opened.contains("\"opened_on\": \"2027-01-01\""));
        assert!(opened.contains("\"reason_closed\": \"gated-auto\""));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_unknown_answer_keeps_the_schedule_and_retries_tomorrow() {
        let dir = scratch("unknown");
        let state = state_with(&[
            ("acme/busy", Status::NotChecked, Some("2027-01-01"), 0),
            ("acme/down", Status::NotChecked, Some("2027-01-01"), 0),
            ("acme/gone", Status::NotChecked, Some("2027-01-01"), 0),
        ]);
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![
            (probe_url("acme/busy").as_str(), 429, ""),
            (probe_url("acme/down").as_str(), 503, ""),
            (probe_url("acme/gone").as_str(), 404, ""),
        ]);
        let report = run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        assert_eq!(report.code, 0);
        assert!(
            report
                .text
                .contains("could not check: 3 (retried tomorrow)"),
            "{}",
            report.text
        );
        assert!(
            report.text.contains(
                "could not check acme/busy (rate limited (HTTP 429)); it is retried tomorrow"
            ),
            "{}",
            report.text
        );
        assert!(report.text.contains("server error (HTTP 503)"));
        assert!(report.text.contains("HTTP 404"));
        let after = closed_state::load(&path).unwrap();
        for e in &after.entries {
            assert_eq!(e.status, Status::Unknown);
            assert_eq!(
                e.checks_done, 0,
                "an unknown answer does not count as a check"
            );
            assert_eq!(e.next_due, Some(day("2027-01-02")));
            assert_eq!(e.last_checked, Some(day("2027-01-01")));
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_transport_failure_is_unknown_with_its_reason() {
        let dir = scratch("transport");
        let state = state_with(&[("acme/net", Status::NotChecked, Some("2027-01-01"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![]).with_error(Canned::failing(
            probe_url("acme/net").as_str(),
            "could not reach the host: timed out",
        ));
        let report = run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        assert!(report.text.contains("timed out"), "{}", report.text);
        assert_eq!(
            closed_state::load(&path).unwrap().entries[0].status,
            Status::Unknown
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_overdue_repository_is_probed_on_the_next_run() {
        let dir = scratch("overdue");
        let state = state_with(&[("acme/late", Status::StillClosed, Some("2027-01-03"), 2)]);
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![(probe_url("acme/late").as_str(), 401, "")]);
        run(
            &fetch,
            &options(&path, None, "2027-01-10"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        let after = closed_state::load(&path).unwrap();
        assert_eq!(after.entries[0].checks_done, 3);
        assert_eq!(
            after.entries[0].next_due,
            Some(day("2027-01-22")),
            "check 4 is four weeks after first closed, however late the run was"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_second_run_on_the_same_day_changes_nothing() {
        let dir = scratch("twice");
        let state = state_with(&[("acme/gated", Status::NotChecked, Some("2027-01-01"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![(probe_url("acme/gated").as_str(), 401, "")]);
        run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        let first = fs::read_to_string(&path).unwrap();
        let report = run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        assert!(report.text.contains("0 due"), "{}", report.text);
        assert_eq!(fs::read_to_string(&path).unwrap(), first);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_token_is_refused_before_any_request() {
        let dir = scratch("token");
        let path = write_state(&dir, &state_with(&[]));
        let fetch = Canned::new(vec![]);
        let options = Options {
            state: &path,
            opened: None,
            today: day("2027-01-01"),
            token: "  ",
        };
        let err = run(&fetch, &options, Pacing::NONE, None).unwrap_err();
        assert!(err.contains("token is empty"), "{err}");
        assert!(fetch.requests.borrow().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_state_file_stops_the_run_with_its_reason() {
        let dir = scratch("nostate");
        let fetch = Canned::new(vec![]);
        let err = run(
            &fetch,
            &options(&dir.join("absent.json"), None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap_err();
        assert!(err.contains("cannot read the state file"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_hook_runs_once_per_opened_repository_and_a_success_marks_it_scanned() {
        let dir = scratch("hook-ok");
        let state = state_with(&[
            ("acme/open", Status::NotChecked, Some("2027-01-01"), 0),
            ("acme/closed", Status::NotChecked, Some("2027-01-01"), 0),
        ]);
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![
            (probe_url("acme/open").as_str(), 200, ""),
            (probe_url("acme/closed").as_str(), 401, ""),
        ]);
        let hook = Recording {
            accept: vec!["acme/open".to_string()],
            seen: RefCell::new(vec![]),
        };
        let report = run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            Some(&hook),
        )
        .unwrap();
        assert_eq!(report.code, 0, "{}", report.text);
        assert!(
            report
                .text
                .contains("scanned this run: 1, scan failures: 0"),
            "{}",
            report.text
        );
        let seen = hook.seen.borrow();
        assert_eq!(seen.len(), 1, "only the opened repository reaches the hook");
        assert_eq!(seen[0].repo, "acme/open");
        assert_eq!(seen[0].opened_on, "2027-01-01");
        let after = closed_state::load(&path).unwrap();
        let open = after
            .entries
            .iter()
            .find(|e| e.repo == "acme/open")
            .unwrap();
        assert_eq!(open.status, Status::Scanned);
        assert_eq!(open.next_due, None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_hook_leaves_the_repository_waiting_and_the_run_fails() {
        let dir = scratch("hook-fail");
        let state = state_with(&[("acme/open", Status::NotChecked, Some("2027-01-01"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![(probe_url("acme/open").as_str(), 200, "")]);
        let hook = Recording {
            accept: vec![],
            seen: RefCell::new(vec![]),
        };
        let report = run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            Some(&hook),
        )
        .unwrap();
        assert_eq!(report.code, 1);
        assert!(
            report
                .text
                .contains("the scan failed for acme/open: refused acme/open"),
            "{}",
            report.text
        );
        assert!(report.text.contains("waiting for a scan: 1"));
        assert_eq!(
            closed_state::load(&path).unwrap().entries[0].status,
            Status::Open
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_waiting_repository_is_offered_to_the_hook_again_the_next_day() {
        let dir = scratch("hook-again");
        let mut state = state_with(&[("acme/open", Status::Open, None, 0)]);
        state.entries[0].last_checked = Some(day("2027-01-01"));
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![]);
        let opened_path = dir.join("opened.json");
        let hook = Recording {
            accept: vec!["acme/open".to_string()],
            seen: RefCell::new(vec![]),
        };
        let report = run(
            &fetch,
            &options(&path, Some(&opened_path), "2027-01-02"),
            Pacing::NONE,
            Some(&hook),
        )
        .unwrap();
        assert_eq!(report.code, 0, "{}", report.text);
        assert!(
            fetch.requests.borrow().is_empty(),
            "an open repository is not probed again"
        );
        assert_eq!(hook.seen.borrow().len(), 1);
        let opened = fs::read_to_string(&opened_path).unwrap();
        assert!(opened.contains("\"run_date\": \"2027-01-02\""));
        assert!(opened.contains("\"repo\": \"acme/open\""), "{opened}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_scanned_repository_is_not_offered_again() {
        let dir = scratch("scanned");
        let state = state_with(&[("acme/done", Status::Scanned, None, 0)]);
        let mut state = state;
        state.entries[0].last_checked = Some(day("2027-01-01"));
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![]);
        let hook = Recording {
            accept: vec!["acme/done".to_string()],
            seen: RefCell::new(vec![]),
        };
        run(
            &fetch,
            &options(&path, None, "2027-01-02"),
            Pacing::NONE,
            Some(&hook),
        )
        .unwrap();
        assert!(hook.seen.borrow().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_state_that_cannot_be_saved_after_a_hook_stops_the_run() {
        let dir = scratch("hook-save");
        let mut state = state_with(&[("acme/open", Status::Open, None, 0)]);
        state.entries[0].last_checked = Some(day("2027-01-01"));
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![]);
        let hook = Recording {
            accept: vec!["acme/open".to_string()],
            seen: RefCell::new(vec![]),
        };
        // The temporary file for the save after the hook is a folder, so the save fails.
        fs::create_dir_all(dir.join("closed.json.tmp")).unwrap();
        let err = run(
            &fetch,
            &options(&path, None, "2027-01-02"),
            Pacing::NONE,
            Some(&hook),
        )
        .unwrap_err();
        assert!(
            err.contains("cannot move") || err.contains("cannot write"),
            "{err}"
        );
        assert_eq!(hook.seen.borrow().len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_opened_list_that_cannot_be_written_stops_the_run() {
        let dir = scratch("opened-fail");
        let path = write_state(&dir, &state_with(&[]));
        let fetch = Canned::new(vec![]);
        let bad = dir.join("missing").join("opened.json");
        let err = run(
            &fetch,
            &options(&path, Some(&bad), "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap_err();
        assert!(err.contains("cannot write"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_state_save_failure_stops_the_run_before_any_hook() {
        let dir = scratch("save-fail");
        let state = state_with(&[("acme/gated", Status::NotChecked, Some("2027-01-01"), 0)]);
        let path = write_state(&dir, &state);
        // A folder where the temporary file must go makes the save fail.
        fs::create_dir_all(dir.join("closed.json.tmp")).unwrap();
        let fetch = Canned::new(vec![(probe_url("acme/gated").as_str(), 401, "")]);
        let err = run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap_err();
        assert!(err.contains("cannot write"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_count_that_cannot_grow_is_refused() {
        let dir = scratch("count");
        let state = state_with(&[(
            "acme/max",
            Status::StillClosed,
            Some("2027-01-01"),
            u32::MAX,
        )]);
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![(probe_url("acme/max").as_str(), 401, "")]);
        let err = run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap_err();
        assert!(err.contains("check count is too large"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_schedule_past_the_calendar_stops_the_run_with_its_reason() {
        let dir = scratch("calendar");
        let mut state = state_with(&[("acme/far", Status::StillClosed, Some("9999-12-20"), 0)]);
        state.entries[0].first_closed = day("9999-12-20");
        let path = write_state(&dir, &state);
        let fetch = Canned::new(vec![(probe_url("acme/far").as_str(), 401, "")]);
        let err = run(
            &fetch,
            &options(&path, None, "9999-12-20"),
            Pacing::NONE,
            None,
        )
        .unwrap_err();
        assert!(err.contains("9999-12-31"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_opened_repository_is_described_as_json() {
        let value = opened_sample().json();
        assert_eq!(value["repo"], "acme/model");
        assert_eq!(value["reason_closed"], "gated-manual");
        assert_eq!(value["opened_on"], "2027-01-01");
    }

    #[test]
    fn a_hook_that_succeeds_gets_the_repository_on_standard_input_and_as_argument() {
        let _spawn = SPAWN_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let dir = scratch("program-ok");
        let capture = dir.join("capture.txt");
        let hook_script = script(
            &dir,
            &format!(
                "printf '%s ' \"$1\" > '{0}'\ncat >> '{0}'",
                capture.display()
            ),
        );
        let hook = ProgramHook {
            program: hook_script,
            timeout: Duration::from_secs(30),
        };
        hook.run(&opened_sample()).unwrap();
        let captured = fs::read_to_string(&capture).unwrap();
        assert!(captured.starts_with("acme/model "), "{captured}");
        let body = captured.trim_start_matches("acme/model ");
        let received: Value = serde_json::from_str(body).unwrap();
        assert_eq!(received, opened_sample().json());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_hook_that_fails_says_how() {
        let _spawn = SPAWN_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let dir = scratch("program-fail");
        let hook = ProgramHook {
            program: script(&dir, "exit 3"),
            timeout: Duration::from_secs(30),
        };
        let err = hook.run(&opened_sample()).unwrap_err();
        assert!(err.contains("exited with"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_hook_that_cannot_start_names_the_program() {
        let _spawn = SPAWN_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let hook = ProgramHook {
            program: PathBuf::from("/nonexistent/mti-hook-test"),
            timeout: Duration::from_secs(30),
        };
        let err = hook.run(&opened_sample()).unwrap_err();
        assert!(
            err.contains("cannot start the hook /nonexistent/mti-hook-test"),
            "{err}"
        );
    }

    #[test]
    fn a_hook_that_hangs_is_stopped_at_the_timeout() {
        let _spawn = SPAWN_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let dir = scratch("program-hang");
        let hook = ProgramHook {
            program: script(&dir, "sleep 30"),
            timeout: Duration::from_millis(200),
        };
        let started = Instant::now();
        let err = hook.run(&opened_sample()).unwrap_err();
        assert!(err.contains("was stopped"), "{err}");
        assert!(started.elapsed() < Duration::from_secs(20));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_hook_that_takes_no_input_still_reports_its_status() {
        let _spawn = SPAWN_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let dir = scratch("program-quiet");
        let hook = ProgramHook {
            program: script(&dir, "exit 0"),
            timeout: Duration::from_secs(30),
        };
        // The hook may exit before reading its input, so a closed pipe is not itself a failure.
        for _ in 0..5 {
            hook.run(&opened_sample()).unwrap();
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_closed_pipe_is_not_an_error_but_other_write_failures_are() {
        struct Broken(io::ErrorKind);
        impl Write for Broken {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::from(self.0))
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        assert!(feed(&mut Broken(io::ErrorKind::BrokenPipe), "x").is_ok());
        let err = feed(&mut Broken(io::ErrorKind::PermissionDenied), "x").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
        let mut sink: Vec<u8> = Vec::new();
        feed(&mut sink, "{}").unwrap();
        assert_eq!(sink, b"{}");
    }

    /// A fake hook process with each step's outcome chosen by the test.
    struct Fake {
        status: Option<ExitStatus>,
        poll_fails: bool,
        halt_fails: bool,
    }

    impl Watched for Fake {
        fn poll(&mut self) -> io::Result<Option<ExitStatus>> {
            if self.poll_fails {
                Err(io::Error::other("poll broke"))
            } else {
                Ok(self.status)
            }
        }

        fn halt(&mut self) -> io::Result<()> {
            if self.halt_fails {
                Err(io::Error::other("kill refused"))
            } else {
                Ok(())
            }
        }
    }

    fn exit_status(code: &str) -> ExitStatus {
        Command::new("/bin/sh")
            .arg("-c")
            .arg(format!("exit {code}"))
            .status()
            .unwrap()
    }

    #[test]
    fn the_supervisor_reports_each_outcome() {
        let _spawn = SPAWN_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let timeout = Duration::from_secs(5);
        let mut done = Fake {
            status: Some(exit_status("0")),
            poll_fails: false,
            halt_fails: false,
        };
        assert!(supervise(&mut done, timeout, "h").is_ok());
        let mut failed = Fake {
            status: Some(exit_status("2")),
            poll_fails: false,
            halt_fails: false,
        };
        assert!(supervise(&mut failed, timeout, "h")
            .unwrap_err()
            .contains("exited with"));
        let mut hung = Fake {
            status: None,
            poll_fails: false,
            halt_fails: false,
        };
        let err = supervise(&mut hung, Duration::ZERO, "h").unwrap_err();
        assert!(err.contains("was stopped"), "{err}");
        let mut hung_and_stuck = Fake {
            status: None,
            poll_fails: false,
            halt_fails: true,
        };
        let err = supervise(&mut hung_and_stuck, Duration::ZERO, "h").unwrap_err();
        assert!(
            err.contains("could not be stopped either: kill refused"),
            "{err}"
        );
        let mut unwatchable = Fake {
            status: None,
            poll_fails: true,
            halt_fails: false,
        };
        let err = supervise(&mut unwatchable, timeout, "h").unwrap_err();
        assert!(
            err.contains("cannot wait for the hook h: poll broke"),
            "{err}"
        );
        assert!(!err.contains("could not be stopped"));
        let mut lost = Fake {
            status: None,
            poll_fails: true,
            halt_fails: true,
        };
        let err = supervise(&mut lost, timeout, "h").unwrap_err();
        assert!(err.contains("could not be stopped either"), "{err}");
    }

    #[test]
    fn a_real_child_can_be_stopped_and_reaped() {
        let _spawn = SPAWN_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut child = Command::new("/bin/sh")
            .arg("-c")
            .arg("sleep 30")
            .spawn()
            .unwrap();
        child.halt().unwrap();
        assert!(child.try_wait().unwrap().is_some());
    }
}
