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

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::closed_state::{self, Entry, JsonState, RecheckState, Status};
use super::fetch::{Fetch, Reply};
use super::recheck::{paced, Pacing};
use super::schedule;
use crate::collect::Report;
use crate::date::Date;

/// Why a closed repository is still closed, as the state file records it.
/// The token is refused (401 or 403), the first file is gated, the Hub says
/// the repository is not found (404), or the repository lists no files.
pub const REASON_REFUSED: &str = "refused";
pub const REASON_GATED: &str = "gated";
pub const REASON_NOT_FOUND: &str = "not_found";
pub const REASON_NO_FILES: &str = "no_files";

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
    /// The repository can be read with the token now, with the 2xx status
    /// that answered.
    Open(u16),
    /// It is closed, for the reason named by one of the `REASON_` constants.
    StillClosed(String),
    /// The probe could not tell, with the reason for the report.
    Unknown(String),
    /// The metadata names a file that is not safe to ask about, so the
    /// repository is left off the schedule.
    Skipped,
}

const UNSAFE_FILE_NAME: &str = "the Hub metadata names a file that cannot be asked about";

/// The Hub's metadata for a model, which names its files. Metadata only.
pub fn api_url(repo: &str) -> String {
    format!("https://huggingface.co/api/models/{repo}")
}

/// The URL of one file of a repository on its main branch.
pub fn resolve_url(repo: &str, file: &str) -> String {
    format!(
        "https://huggingface.co/{repo}/resolve/main/{}",
        encode_file_path(file)
    )
}

/// The Hub's metadata for a dataset. Metadata only.
pub fn dataset_api_url(repo: &str) -> String {
    format!("https://huggingface.co/api/datasets/{repo}")
}

/// The URL of one file of a dataset on its main branch.
pub fn dataset_resolve_url(repo: &str, file: &str) -> String {
    format!(
        "https://huggingface.co/datasets/{repo}/resolve/main/{}",
        encode_file_path(file)
    )
}

/// Whether a closed repository is a model or a dataset. The probe asks the
/// models API first and falls back to the datasets API when the models API
/// does not know the id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Model,
    Dataset,
}

/// Turns one answer into a verdict. A 2xx answer is open, 401 and 403 mean the
/// token is refused, and 404 means not found. Both refusals and not-found
/// stay closed. A 429, a 5xx, a network failure or any other answer is unknown.
pub fn classify(answer: Result<Reply, String>) -> Verdict {
    match answer {
        Ok(reply) => match reply.status {
            200..=299 => Verdict::Open(reply.status),
            401 | 403 => Verdict::StillClosed(REASON_REFUSED.to_string()),
            404 => Verdict::StillClosed(REASON_NOT_FOUND.to_string()),
            429 => Verdict::Unknown("rate limited (HTTP 429)".to_string()),
            500..=599 => Verdict::Unknown(format!("server error (HTTP {})", reply.status)),
            other => Verdict::Unknown(format!("unexpected answer (HTTP {other})")),
        },
        Err(reason) => Verdict::Unknown(reason),
    }
}

/// Whether a file name from the metadata is a relative path that can be asked
/// about. Printable ASCII is allowed, because the name is percent-encoded in the
/// URL. Control characters, NUL, backslashes, absolute paths and `.` or `..`
/// parts are refused.
fn safe_file(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('/')
        && name
            .bytes()
            .all(|b| (0x20..=0x7e).contains(&b) && b != b'\\')
        && name
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// Percent-encodes a file path for a URL, keeping the `/` separators.
fn encode_file_path(file: &str) -> String {
    let mut encoded = String::with_capacity(file.len());
    for b in file.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'/') {
            encoded.push(char::from(b));
        } else {
            encoded.push_str(&format!("%{b:02X}"));
        }
    }
    encoded
}

/// Files the Hub serves without a grant, so asking about one says nothing about
/// whether the repository is open. Readme and licence files and the git
/// attributes file stay public on gated repositories.
fn public_by_default(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == ".gitattributes"
        || lower.starts_with("readme")
        || lower.starts_with("license")
        || lower.ends_with(".md")
}

/// The first file the metadata lists that is not public by default. `Ok(None)`
/// means it lists none to ask about.
pub fn first_file(metadata: &str) -> Result<Option<String>, String> {
    let value: Value =
        serde_json::from_str(metadata).map_err(|e| format!("the Hub metadata is not JSON: {e}"))?;
    let siblings = value
        .get("siblings")
        .and_then(Value::as_array)
        .ok_or_else(|| "the Hub metadata lists no files".to_string())?;
    for sibling in siblings {
        let name = sibling
            .get("rfilename")
            .and_then(Value::as_str)
            .ok_or_else(|| "the Hub metadata names a file without a name".to_string())?;
        if public_by_default(name) {
            continue;
        }
        if !safe_file(name) {
            return Err(format!("{UNSAFE_FILE_NAME}: {name:?}"));
        }
        return Ok(Some(name.to_string()));
    }
    Ok(None)
}

/// Decides whether a repository is open with the token's identity. The
/// metadata is asked first. A refusal or a 404 is closed, and so is a
/// repository that lists no files. Otherwise its first file gets a HEAD, so
/// an open answer means that file can be read. A file refused there means the
/// repository is gated.
pub fn probe(fetch: &dyn Fetch, repo: &str, token: &str, pacing: Pacing) -> Verdict {
    let headers = [("Authorization", format!("Bearer {token}"))];
    let model = match paced(pacing, || fetch.get(&api_url(repo), &headers)) {
        Ok(reply) => reply,
        Err(reason) => return Verdict::Unknown(reason),
    };
    // A model id that the models API does not know may be a dataset.
    let (kind, reply) = if model.status == 404 {
        match paced(pacing, || fetch.get(&dataset_api_url(repo), &headers)) {
            Ok(dataset) if (200..300).contains(&dataset.status) => (Kind::Dataset, dataset),
            Ok(_) => (Kind::Model, model),
            Err(reason) => return Verdict::Unknown(reason),
        }
    } else {
        (Kind::Model, model)
    };
    if !(200..300).contains(&reply.status) {
        return classify(Ok(reply));
    }
    let file = match first_file(&reply.body) {
        Ok(Some(file)) => file,
        Ok(None) => return Verdict::StillClosed(REASON_NO_FILES.to_string()),
        Err(reason) if reason.starts_with(UNSAFE_FILE_NAME) => return Verdict::Skipped,
        Err(reason) => return Verdict::Unknown(reason),
    };
    let url = match kind {
        Kind::Model => resolve_url(repo, &file),
        Kind::Dataset => dataset_resolve_url(repo, &file),
    };
    match classify(paced(pacing, || fetch.head(&url, &headers))) {
        Verdict::StillClosed(reason) if reason == REASON_REFUSED => {
            Verdict::StillClosed(REASON_GATED.to_string())
        }
        other => other,
    }
}

/// One repository as the opened list and the hook see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedRepo {
    pub repo: String,
    pub reason_closed: String,
    pub first_closed: String,
    pub opened_on: String,
    pub categories: Vec<String>,
}

impl OpenedRepo {
    fn of(entry: &Entry) -> OpenedRepo {
        OpenedRepo {
            repo: entry.repo.clone(),
            reason_closed: entry.reason.as_str().to_string(),
            first_closed: entry.first_closed.to_string(),
            // An open entry always has its check date; the state file is refused otherwise.
            opened_on: entry.last_checked.unwrap_or(entry.first_closed).to_string(),
            categories: entry.categories.clone(),
        }
    }

    /// The JSON object for this repository, as the opened list and the hook use it.
    pub fn json(&self) -> Value {
        json!({
            "repo": &self.repo,
            "reason_closed": &self.reason_closed,
            "first_closed": &self.first_closed,
            "opened_on": &self.opened_on,
            "categories": &self.categories,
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
    /// When set, a one-off pass: it probes exactly these scheduled repositories,
    /// whatever their due date, and a repository still closed keeps its check
    /// count and its next due date.
    pub once: Option<&'a BTreeSet<String>>,
    /// Closes the access ticket of each repository the probe finds open.
    pub closer: Option<Closer<'a>>,
}

/// The admin route that closes a repository's access ticket, with the Access
/// service token that is allowed to call it. The secret is never printed.
#[derive(Clone, Copy)]
pub struct Closer<'a> {
    pub url: &'a str,
    pub client_id: &'a str,
    pub client_secret: &'a str,
}

/// The admin route that closes an access ticket for one repository.
pub const CLOSE_URL: &str = "https://api.senbon.dev/admin/v1/tickets/access/close";

/// The body the ticket closer checks field by field: the repository, the
/// status its check got, and when the check ran in milliseconds since 1970.
pub fn close_body(repo: &str, http_status: u16, checked_at_ms: u64) -> String {
    json!({
        "repo": repo,
        "http_status": http_status,
        "checked_at": checked_at_ms,
    })
    .to_string()
}

/// Posts one opened repository to the ticket closer and returns the HTTP status.
pub fn close_ticket(
    fetch: &dyn Fetch,
    closer: &Closer,
    repo: &str,
    http_status: u16,
    checked_at_ms: u64,
) -> Result<u16, String> {
    let body = close_body(repo, http_status, checked_at_ms);
    let headers = [
        ("CF-Access-Client-Id", closer.client_id.to_string()),
        ("CF-Access-Client-Secret", closer.client_secret.to_string()),
    ];
    fetch
        .post_json(closer.url, &body, &headers)
        .map(|reply| reply.status)
}

/// Closes the access ticket of a repository whose scan was recorded. The
/// repository is checked again just before, so the close carries that check.
fn close_after_scan(
    fetch: &dyn Fetch,
    closer: &Closer,
    repo: &str,
    token: &str,
    pacing: Pacing,
) -> Result<String, String> {
    match probe(fetch, repo, token, pacing) {
        Verdict::Open(http_status) => {
            let checked_at_ms = checked_at_ms()?;
            match close_ticket(fetch, closer, repo, http_status, checked_at_ms) {
                Ok(code) if (200..300).contains(&code) => {
                    Ok(format!("closed the access ticket for {repo} (HTTP {code})"))
                }
                Ok(code) => Err(format!("the ticket close for {repo} returned HTTP {code}")),
                Err(reason) => Err(format!("the ticket close for {repo} failed: {reason}")),
            }
        }
        other => Err(format!(
            "the access ticket for {repo} was not closed: the repository no longer answers as open ({other:?})"
        )),
    }
}

#[derive(Default)]
struct Counts {
    due: usize,
    open: usize,
    still_closed: usize,
    unknown: usize,
    skipped: usize,
    scanned: usize,
}

fn checked_at_ms() -> Result<u64, String> {
    let since = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "the clock is before 1970, so the check time cannot be sent".to_string())?;
    u64::try_from(since.as_millis()).map_err(|_| "the check time is too large to send".to_string())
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
    let mut store = JsonState::open(options.state)?;
    let mut counts = Counts::default();
    let mut lines = Vec::new();
    let mut opened_now = Vec::new();
    let tomorrow = Date::from_days_since_epoch(options.today.days_since_epoch() + 1);

    let mut failures = Vec::new();
    let (batch, counting) = match options.once {
        Some(repos) => (
            store
                .entries()
                .into_iter()
                .filter(|e| {
                    repos.contains(&e.repo) && (e.status.is_scheduled() || e.status == Status::Open)
                })
                .collect(),
            false,
        ),
        None => (store.due(options.today), true),
    };
    for mut entry in batch {
        counts.due += 1;
        let verdict = probe(fetch, &entry.repo, options.token, pacing);
        entry.last_checked = Some(options.today);
        entry.last_reason = None;
        match verdict {
            Verdict::Open(_) => {
                counts.open += 1;
                entry.status = Status::Open;
                entry.next_due = None;
                opened_now.push(entry.repo.clone());
            }
            Verdict::Skipped => {
                counts.skipped += 1;
                entry.status = Status::Skipped;
                entry.next_due = None;
                lines.push(format!(
                    "{}: unsafe metadata file name, skipped",
                    entry.repo
                ));
            }
            Verdict::StillClosed(reason) => {
                counts.still_closed += 1;
                if counting {
                    entry.checks_done = entry
                        .checks_done
                        .checked_add(1)
                        .ok_or_else(|| format!("{}: the check count is too large", entry.repo))?;
                    entry.next_due =
                        Some(schedule::next_due(entry.first_closed, entry.checks_done)?);
                }
                if !counting && entry.next_due.is_none() {
                    entry.next_due = Some(tomorrow);
                }
                entry.status = Status::StillClosed;
                entry.last_reason = Some(reason);
            }
            Verdict::Unknown(reason) => {
                counts.unknown += 1;
                entry.status = Status::Unknown;
                if counting {
                    entry.next_due = Some(tomorrow);
                }
                lines.push(format!(
                    "could not check {} ({reason}); it is retried tomorrow",
                    entry.repo
                ));
            }
        }
        store.update(entry)?;
    }
    if counts.due > 0 {
        store.commit()?;
    }

    if let Some(path) = options.opened {
        let pending: Vec<Value> = store
            .entries()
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

    if let Some(hook) = hook {
        for mut entry in store.entries() {
            if entry.status != Status::Open {
                continue;
            }
            let opened = OpenedRepo::of(&entry);
            match hook.run(&opened) {
                Ok(()) => {
                    let repo = opened.repo.clone();
                    entry.status = Status::Scanned;
                    entry.next_due = None;
                    store.update(entry)?;
                    store.commit()?;
                    counts.scanned += 1;
                    if let Some(closer) = &options.closer {
                        match close_after_scan(fetch, closer, &repo, options.token, pacing) {
                            Ok(line) => lines.push(line),
                            Err(reason) => failures.push(reason),
                        }
                    }
                }
                Err(reason) => {
                    failures.push(format!("the scan failed for {}: {reason}", opened.repo));
                }
            }
        }
    }

    let pending = store
        .entries()
        .iter()
        .filter(|e| e.status == Status::Open)
        .count();
    let mut text = vec![
        format!(
            "recheck-closed: {} repositories in the state, {} due on or before {}",
            store.entries().len(),
            counts.due,
            options.today
        ),
        format!(
            "open: {}, still closed: {}, could not check: {} (retried tomorrow)",
            counts.open, counts.still_closed, counts.unknown
        ),
        format!("waiting for a scan: {pending}"),
    ];
    if counts.skipped > 0 {
        text.push(format!(
            "skipped for an unsafe file name: {}",
            counts.skipped
        ));
    }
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
                    last_reason: None,
                    categories: vec!["MT-EXEC-DESERIALISE".to_string()],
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
            once: None,
            closer: None,
        }
    }

    fn opened_sample() -> OpenedRepo {
        OpenedRepo {
            repo: "acme/model".to_string(),
            reason_closed: "gated-manual".to_string(),
            first_closed: "2026-12-25".to_string(),
            opened_on: "2027-01-01".to_string(),
            categories: vec!["MT-EXEC-DESERIALISE".to_string()],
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

    const SIBLINGS: &str = r#"{"siblings":[{"rfilename":"config.json"}]}"#;
    const NO_SIBLINGS: &str = r#"{"siblings":[]}"#;

    /// The routes a repository answers with: its metadata, then its first file.
    /// A 404, a rate limit or a server error is given by the metadata alone.
    fn routes(repo: &str, status: u16) -> Vec<(String, u16, &'static str)> {
        if status == 404 {
            return vec![(api_url(repo), 404, ""), (dataset_api_url(repo), 404, "")];
        }
        if status == 429 || (500..600).contains(&status) {
            return vec![(api_url(repo), status, "")];
        }
        vec![
            (api_url(repo), 200, SIBLINGS),
            (resolve_url(repo, "config.json"), status, ""),
        ]
    }

    fn canned(routes: Vec<(String, u16, &'static str)>) -> Canned {
        let borrowed: Vec<(&str, u16, &str)> = routes
            .iter()
            .map(|(p, s, b)| (p.as_str(), *s, *b))
            .collect();
        Canned::new(borrowed)
    }

    #[test]
    fn the_probe_reads_the_metadata_and_then_the_first_file() {
        assert_eq!(
            api_url("acme/model"),
            "https://huggingface.co/api/models/acme/model"
        );
        assert_eq!(
            resolve_url("acme/model", "config.json"),
            "https://huggingface.co/acme/model/resolve/main/config.json"
        );
    }

    #[test]
    fn answers_are_classified_as_open_closed_or_unknown() {
        let reply = |status| {
            Ok(Reply {
                status,
                body: String::new(),
                link: None,
            })
        };
        assert_eq!(classify(reply(200)), Verdict::Open(200));
        assert_eq!(classify(reply(204)), Verdict::Open(204));
        assert_eq!(
            classify(reply(401)),
            Verdict::StillClosed(REASON_REFUSED.to_string())
        );
        assert_eq!(
            classify(reply(403)),
            Verdict::StillClosed(REASON_REFUSED.to_string())
        );
        assert_eq!(
            classify(reply(404)),
            Verdict::StillClosed(REASON_NOT_FOUND.to_string()),
            "a 404 is not found and stays closed; it is never unknown or removed"
        );
        assert!(matches!(classify(reply(429)), Verdict::Unknown(r) if r.contains("HTTP 429")));
        assert!(matches!(classify(reply(503)), Verdict::Unknown(r) if r.contains("HTTP 503")));
        assert!(matches!(classify(reply(302)), Verdict::Unknown(r) if r.contains("HTTP 302")));
        assert_eq!(
            classify(Err("timed out".to_string())),
            Verdict::Unknown("timed out".to_string())
        );
    }

    fn probe_with(routes: Vec<(String, u16, &'static str)>) -> Verdict {
        let fetch = canned(routes);
        probe(&fetch, "acme/model", TOKEN, Pacing::NONE)
    }

    #[test]
    fn an_open_repository_is_open_when_its_first_file_answers() {
        assert_eq!(probe_with(routes("acme/model", 200)), Verdict::Open(200));
    }

    #[test]
    fn a_gated_first_file_is_gated_and_a_missing_one_is_not_found() {
        assert_eq!(
            probe_with(routes("acme/model", 403)),
            Verdict::StillClosed(REASON_GATED.to_string())
        );
        assert_eq!(
            probe_with(routes("acme/model", 404)),
            Verdict::StillClosed(REASON_NOT_FOUND.to_string()),
            "a missing first file is not found, which is closed, not unknown"
        );
    }

    #[test]
    fn a_refused_or_missing_repository_is_closed_by_its_metadata() {
        assert_eq!(
            probe_with(vec![(api_url("acme/model"), 401, "")]),
            Verdict::StillClosed(REASON_REFUSED.to_string())
        );
        assert_eq!(
            probe_with(routes("acme/model", 404)),
            Verdict::StillClosed(REASON_NOT_FOUND.to_string())
        );
    }

    #[test]
    fn a_repository_that_lists_no_files_is_closed() {
        assert_eq!(
            probe_with(vec![(api_url("acme/model"), 200, NO_SIBLINGS)]),
            Verdict::StillClosed(REASON_NO_FILES.to_string())
        );
    }

    #[test]
    fn a_rate_limit_or_server_error_on_either_request_is_unknown() {
        assert!(matches!(
            probe_with(vec![(api_url("acme/model"), 429, "")]),
            Verdict::Unknown(_)
        ));
        assert!(matches!(
            probe_with(vec![(api_url("acme/model"), 500, "")]),
            Verdict::Unknown(_)
        ));
        assert!(matches!(
            probe_with(vec![
                (api_url("acme/model"), 200, SIBLINGS),
                (resolve_url("acme/model", "config.json"), 503, "")
            ]),
            Verdict::Unknown(_)
        ));
        assert!(matches!(
            probe_with(vec![
                (api_url("acme/model"), 200, SIBLINGS),
                (resolve_url("acme/model", "config.json"), 429, "")
            ]),
            Verdict::Unknown(_)
        ));
    }

    #[test]
    fn a_network_failure_on_either_request_is_unknown_with_its_reason() {
        let fetch = Canned::new(vec![]).with_error(Canned::failing(
            api_url("acme/model").as_str(),
            "could not reach the host: timed out",
        ));
        assert_eq!(
            probe(&fetch, "acme/model", TOKEN, Pacing::NONE),
            Verdict::Unknown("could not reach the host: timed out".to_string())
        );
        let second = Canned::new(vec![(api_url("acme/model").as_str(), 200, SIBLINGS)]).with_error(
            Canned::failing(
                resolve_url("acme/model", "config.json").as_str(),
                "reset by peer",
            ),
        );
        assert_eq!(
            probe(&second, "acme/model", TOKEN, Pacing::NONE),
            Verdict::Unknown("reset by peer".to_string())
        );
    }

    #[test]
    fn metadata_that_cannot_be_read_is_unknown() {
        assert!(matches!(
            probe_with(vec![(api_url("acme/model"), 200, "<html>")]),
            Verdict::Unknown(r) if r.contains("not JSON")
        ));
        assert!(matches!(
            probe_with(vec![(api_url("acme/model"), 200, "{}")]),
            Verdict::Unknown(r) if r.contains("lists no files")
        ));
        assert!(matches!(
            probe_with(vec![(api_url("acme/model"), 200, r#"{"siblings":[{"size":1}]}"#)]),
            Verdict::Unknown(r) if r.contains("without a name")
        ));
        assert!(matches!(
            probe_with(vec![(
                api_url("acme/model"),
                200,
                r#"{"siblings":[{"rfilename":"../x"}]}"#
            )]),
            Verdict::Skipped
        ));
    }

    fn dataset_routes(repo: &str, file_status: u16) -> Vec<(String, u16, &'static str)> {
        vec![
            (api_url(repo), 404, ""),
            (dataset_api_url(repo), 200, SIBLINGS),
            (dataset_resolve_url(repo, "config.json"), file_status, ""),
        ]
    }

    #[test]
    fn a_dataset_is_probed_through_the_datasets_api_and_its_own_file_route() {
        assert_eq!(
            probe_with(dataset_routes("acme/model", 200)),
            Verdict::Open(200)
        );
        let fetch = canned(dataset_routes("acme/model", 403));
        assert_eq!(
            probe(&fetch, "acme/model", TOKEN, Pacing::NONE),
            Verdict::StillClosed(REASON_GATED.to_string())
        );
        let requests = fetch.requests.borrow();
        assert_eq!(
            requests.len(),
            3,
            "model metadata, dataset metadata, then the dataset file"
        );
        assert_eq!(requests[1].0, dataset_api_url("acme/model"));
        assert_eq!(
            requests[2].0,
            dataset_resolve_url("acme/model", "config.json")
        );
    }

    #[test]
    fn a_dataset_whose_metadata_cannot_be_read_is_unknown_not_closed() {
        let fetch = canned(vec![(api_url("acme/model"), 404, "")]);
        assert!(matches!(
            probe(&fetch, "acme/model", TOKEN, Pacing::NONE),
            Verdict::Unknown(_)
        ));
    }

    #[test]
    fn a_missing_model_that_is_also_no_dataset_stays_not_found() {
        assert_eq!(
            probe_with(vec![
                (api_url("acme/model"), 404, ""),
                (dataset_api_url("acme/model"), 404, ""),
            ]),
            Verdict::StillClosed(REASON_NOT_FOUND.to_string())
        );
    }

    fn test_closer() -> Closer<'static> {
        Closer {
            url: CLOSE_URL,
            client_id: "client-id",
            client_secret: "client-secret",
        }
    }

    fn accepting(repo: &str) -> Recording {
        Recording {
            accept: vec![repo.to_string()],
            seen: RefCell::new(vec![]),
        }
    }

    #[test]
    fn an_open_repository_has_its_access_ticket_closed_once_with_the_service_token() {
        let dir = scratch("close");
        let state = state_with(&[("acme/model", Status::NotChecked, Some("2026-12-28"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = canned(vec![
            (api_url("acme/model"), 200, SIBLINGS),
            (resolve_url("acme/model", "config.json"), 200, ""),
            (CLOSE_URL.to_string(), 200, ""),
        ]);
        let options = Options {
            closer: Some(test_closer()),
            ..options(&path, None, "2026-12-28")
        };
        let hook = accepting("acme/model");
        let report = run(&fetch, &options, Pacing::NONE, Some(&hook)).unwrap();
        assert_eq!(report.code, 0, "{}", report.text);
        assert!(report
            .text
            .contains("closed the access ticket for acme/model (HTTP 200)"));
        let requests = fetch.requests.borrow();
        assert_eq!(
            requests.len(),
            5,
            "the check and its file, the check again after the scan and its file, then one close"
        );
        assert_eq!(requests[4].0, CLOSE_URL);
        assert!(requests[4].1.contains(&"CF-Access-Client-Id".to_string()));
        assert!(requests[4]
            .1
            .contains(&"CF-Access-Client-Secret".to_string()));
        let after = closed_state::load(&path).unwrap();
        assert_eq!(after.entries[0].status, Status::Scanned);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_ticket_close_the_route_refuses_is_reported_and_fails_the_run() {
        let dir = scratch("close-refused");
        let state = state_with(&[("acme/model", Status::NotChecked, Some("2026-12-28"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = canned(vec![
            (api_url("acme/model"), 200, SIBLINGS),
            (resolve_url("acme/model", "config.json"), 200, ""),
            (CLOSE_URL.to_string(), 400, r#"{"error":"invalid_ticket"}"#),
        ]);
        let options = Options {
            closer: Some(test_closer()),
            ..options(&path, None, "2026-12-28")
        };
        let hook = accepting("acme/model");
        let report = run(&fetch, &options, Pacing::NONE, Some(&hook)).unwrap();
        assert_eq!(report.code, 1);
        assert!(report
            .text
            .contains("the ticket close for acme/model returned HTTP 400"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_ticket_close_that_cannot_be_sent_is_reported_and_fails_the_run() {
        let dir = scratch("close-unsent");
        let state = state_with(&[("acme/model", Status::NotChecked, Some("2026-12-28"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = canned(vec![
            (api_url("acme/model"), 200, SIBLINGS),
            (resolve_url("acme/model", "config.json"), 200, ""),
        ]);
        let options = Options {
            closer: Some(test_closer()),
            ..options(&path, None, "2026-12-28")
        };
        let hook = accepting("acme/model");
        let report = run(&fetch, &options, Pacing::NONE, Some(&hook)).unwrap();
        assert_eq!(report.code, 1);
        assert!(report
            .text
            .contains("the ticket close for acme/model failed"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_first_file_skips_files_the_hub_serves_without_a_grant() {
        let listing = r#"{"siblings":[{"rfilename":"README.md"},{"rfilename":".gitattributes"},{"rfilename":"LICENSE"},{"rfilename":"notes.md"},{"rfilename":"weights/a.bin"}]}"#;
        assert_eq!(
            first_file(listing).unwrap(),
            Some("weights/a.bin".to_string())
        );
        assert_eq!(
            first_file(r#"{"siblings":[{"rfilename":"README.md"}]}"#).unwrap(),
            None
        );
    }

    #[test]
    fn a_readme_listed_first_does_not_make_a_gated_repository_open() {
        let metadata = r#"{"siblings":[{"rfilename":"README.md"},{"rfilename":"model.bin"}]}"#;
        let fetch = canned(vec![
            (api_url("acme/model"), 200, metadata),
            (resolve_url("acme/model", "model.bin"), 403, ""),
        ]);
        assert_eq!(
            probe(&fetch, "acme/model", TOKEN, Pacing::NONE),
            Verdict::StillClosed(REASON_GATED.to_string())
        );
    }

    #[test]
    fn a_one_off_pass_probes_only_the_named_repositories_and_keeps_their_schedule() {
        let dir = scratch("once");
        let state = state_with(&[
            ("acme/named", Status::NotChecked, Some("2027-01-01"), 0),
            ("acme/other", Status::NotChecked, Some("2027-01-01"), 0),
        ]);
        let path = write_state(&dir, &state);
        let fetch = canned(routes("acme/named", 403));
        let once: BTreeSet<String> = ["acme/named".to_string()].into_iter().collect();
        let options = Options {
            once: Some(&once),
            ..options(&path, None, "2026-12-28")
        };
        run(&fetch, &options, Pacing::NONE, None).unwrap();
        let after = closed_state::load(&path).unwrap();
        let named = after
            .entries
            .iter()
            .find(|e| e.repo == "acme/named")
            .unwrap();
        assert_eq!(named.status, Status::StillClosed);
        assert_eq!(
            named.checks_done, 0,
            "a one-off pass is not a scheduled check"
        );
        assert_eq!(named.next_due, Some(day("2027-01-01")));
        assert_eq!(named.last_checked, Some(day("2026-12-28")));
        let other = after
            .entries
            .iter()
            .find(|e| e.repo == "acme/other")
            .unwrap();
        assert_eq!(other.status, Status::NotChecked);
        assert_eq!(other.last_checked, None);
        assert_eq!(fetch.requests.borrow().len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_close_body_carries_the_repository_the_status_and_the_check_time() {
        let body: Value =
            serde_json::from_str(&close_body("acme/model", 206, 1_790_000_000_000)).unwrap();
        assert_eq!(body["repo"], "acme/model");
        assert_eq!(body["http_status"], 206);
        assert_eq!(body["checked_at"], 1_790_000_000_000u64);
    }

    #[test]
    fn a_one_off_pass_closes_the_ticket_of_a_repository_already_marked_open() {
        let dir = scratch("once-reclose");
        let mut state = state_with(&[("acme/open", Status::NotChecked, None, 0)]);
        state.entries[0].status = Status::Open;
        state.entries[0].last_checked = Some(day("2026-12-27"));
        let path = write_state(&dir, &state);
        let fetch = canned(vec![
            (api_url("acme/open"), 200, SIBLINGS),
            (resolve_url("acme/open", "config.json"), 200, ""),
            (CLOSE_URL.to_string(), 200, ""),
        ]);
        let once: BTreeSet<String> = ["acme/open".to_string()].into_iter().collect();
        let options = Options {
            once: Some(&once),
            closer: Some(test_closer()),
            ..options(&path, None, "2026-12-28")
        };
        let hook = accepting("acme/open");
        let report = run(&fetch, &options, Pacing::NONE, Some(&hook)).unwrap();
        assert_eq!(report.code, 0, "{}", report.text);
        assert!(report
            .text
            .contains("closed the access ticket for acme/open (HTTP 200)"));
        assert_eq!(fetch.requests.borrow().len(), 5);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_closer_is_never_called_for_a_repository_whose_scan_was_not_recorded() {
        let dir = scratch("close-unscanned");
        let state = state_with(&[("acme/model", Status::NotChecked, Some("2026-12-28"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = canned(vec![
            (api_url("acme/model"), 200, SIBLINGS),
            (resolve_url("acme/model", "config.json"), 200, ""),
            (CLOSE_URL.to_string(), 200, ""),
        ]);
        let options = Options {
            closer: Some(test_closer()),
            ..options(&path, None, "2026-12-28")
        };
        let hook = Recording {
            accept: vec![],
            seen: RefCell::new(vec![]),
        };
        let report = run(&fetch, &options, Pacing::NONE, Some(&hook)).unwrap();
        assert_eq!(report.code, 1);
        assert!(report.text.contains("the scan failed for acme/model"));
        assert_eq!(
            fetch.requests.borrow().len(),
            2,
            "the check and its file, and no close"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// Answers the first metadata request as open and every later one as
    /// refused, so a check made after the scan sees the repository closed.
    struct ClosesAgain {
        metadata_requests: RefCell<usize>,
        posts: RefCell<usize>,
    }

    impl Fetch for ClosesAgain {
        fn get(
            &self,
            url: &str,
            _headers: crate::collect::fetch::Headers,
        ) -> Result<Reply, String> {
            assert_eq!(url, api_url("acme/model"));
            let mut count = self.metadata_requests.borrow_mut();
            *count += 1;
            let status = if *count == 1 { 200 } else { 401 };
            Ok(Reply {
                status,
                body: if status == 200 {
                    SIBLINGS.to_string()
                } else {
                    String::new()
                },
                link: None,
            })
        }

        fn head(
            &self,
            _url: &str,
            _headers: crate::collect::fetch::Headers,
        ) -> Result<Reply, String> {
            Ok(Reply {
                status: 200,
                body: String::new(),
                link: None,
            })
        }

        fn post_json(
            &self,
            _url: &str,
            _body: &str,
            _headers: crate::collect::fetch::Headers,
        ) -> Result<Reply, String> {
            *self.posts.borrow_mut() += 1;
            Ok(Reply {
                status: 200,
                body: String::new(),
                link: None,
            })
        }
    }

    #[test]
    fn a_repository_closed_again_before_the_close_is_not_closed() {
        let dir = scratch("close-again");
        let state = state_with(&[("acme/model", Status::NotChecked, Some("2026-12-28"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = ClosesAgain {
            metadata_requests: RefCell::new(0),
            posts: RefCell::new(0),
        };
        let options = Options {
            closer: Some(test_closer()),
            ..options(&path, None, "2026-12-28")
        };
        let hook = accepting("acme/model");
        let report = run(&fetch, &options, Pacing::NONE, Some(&hook)).unwrap();
        assert_eq!(report.code, 1);
        assert!(report.text.contains(
            "the access ticket for acme/model was not closed: the repository no longer answers as open"
        ));
        assert_eq!(*fetch.posts.borrow(), 0, "no close is sent");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_legitimate_file_name_with_punctuation_is_asked_about_with_its_characters_encoded() {
        let name = "poc; id > pwned #.mlpackage/manifest.json";
        assert_eq!(
            resolve_url("acme/model", name),
            "https://huggingface.co/acme/model/resolve/main/poc%3B%20id%20%3E%20pwned%20%23.mlpackage/manifest.json"
        );
        assert_eq!(
            dataset_resolve_url("acme/data", "a b/c?d.json"),
            "https://huggingface.co/datasets/acme/data/resolve/main/a%20b/c%3Fd.json"
        );
        let listing = r#"{"siblings":[{"rfilename":"poc; id > pwned #.mlpackage/manifest.json"}]}"#;
        let fetch = canned(vec![
            (api_url("edferr/coreml-rce-poc"), 200, listing),
            (resolve_url("edferr/coreml-rce-poc", name), 401, ""),
        ]);
        assert_eq!(
            probe(&fetch, "edferr/coreml-rce-poc", TOKEN, Pacing::NONE),
            Verdict::StillClosed(REASON_GATED.to_string())
        );
        assert_eq!(fetch.requests.borrow().len(), 2);
    }

    #[test]
    fn an_unsafe_file_name_is_reported_once_and_leaves_the_schedule() {
        let dir = scratch("unsafe-name");
        let state = state_with(&[("acme/traversal", Status::NotChecked, Some("2026-12-28"), 0)]);
        let path = write_state(&dir, &state);
        let unsafe_listing = r#"{"siblings":[{"rfilename":"../escape.bin"}]}"#;
        let fetch = canned(vec![(api_url("acme/traversal"), 200, unsafe_listing)]);
        let report = run(
            &fetch,
            &options(&path, None, "2026-12-28"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        assert_eq!(report.code, 0, "{}", report.text);
        assert!(report
            .text
            .contains("acme/traversal: unsafe metadata file name, skipped"));
        assert!(report.text.contains("skipped for an unsafe file name: 1"));
        let after = closed_state::load(&path).unwrap();
        assert_eq!(after.entries[0].status, Status::Skipped);
        assert_eq!(after.entries[0].next_due, None);

        let later = canned(vec![]);
        let again = run(
            &later,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        assert!(
            later.requests.borrow().is_empty(),
            "a skipped repository is not asked again"
        );
        assert!(!again.text.contains("unsafe metadata file name"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_one_off_pass_that_finds_a_repository_open_takes_it_off_the_schedule() {
        let dir = scratch("once-open");
        let state = state_with(&[("acme/open", Status::NotChecked, Some("2027-01-01"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = canned(routes("acme/open", 200));
        let once: BTreeSet<String> = ["acme/open".to_string()].into_iter().collect();
        let options = Options {
            once: Some(&once),
            ..options(&path, None, "2026-12-28")
        };
        run(&fetch, &options, Pacing::NONE, None).unwrap();
        let after = closed_state::load(&path).unwrap();
        assert_eq!(after.entries[0].status, Status::Open);
        assert_eq!(after.entries[0].next_due, None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_first_file_is_read_from_the_metadata() {
        assert_eq!(
            first_file(SIBLINGS).unwrap(),
            Some("config.json".to_string())
        );
        assert_eq!(first_file(NO_SIBLINGS).unwrap(), None);
        assert_eq!(
            first_file(r#"{"siblings":[{"rfilename":"weights/a.bin"}]}"#).unwrap(),
            Some("weights/a.bin".to_string())
        );
        assert!(first_file(r#"{"siblings":[{"rfilename":""}]}"#).is_err());
        assert!(first_file(r#"{"siblings":[{"rfilename":"a//b"}]}"#).is_err());
        for refused in [
            "../x",
            "a/../b",
            "./a",
            "a/./b",
            "/etc/passwd",
            "a\\b",
            "a\u{0}b",
            "a\nb",
            "a\tb",
            "caf\u{e9}.bin",
        ] {
            let listing = serde_json::json!({ "siblings": [{ "rfilename": refused }] }).to_string();
            assert!(
                matches!(first_file(&listing), Err(r) if r.starts_with(UNSAFE_FILE_NAME)),
                "{refused:?} must be refused"
            );
        }
        assert_eq!(
            first_file(
                r#"{"siblings":[{"rfilename":"poc; id > pwned #.mlpackage/manifest.json"}]}"#
            )
            .unwrap(),
            Some("poc; id > pwned #.mlpackage/manifest.json".to_string())
        );
    }

    #[test]
    fn a_not_found_repository_is_still_closed_and_moves_on_with_its_reason() {
        let dir = scratch("not-found");
        let state = state_with(&[("acme/gone", Status::NotChecked, Some("2027-01-01"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = canned(routes("acme/gone", 404));
        let report = run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        assert_eq!(report.code, 0);
        assert!(
            !report.text.contains("could not check: 1"),
            "{}",
            report.text
        );
        let after = closed_state::load(&path).unwrap();
        let e = &after.entries[0];
        assert_eq!(e.status, Status::StillClosed);
        assert_eq!(e.last_reason.as_deref(), Some(REASON_NOT_FOUND));
        assert_eq!(e.checks_done, 1, "a not found answer counts as a check");
        assert_eq!(
            e.next_due,
            Some(day("2027-01-08")),
            "the schedule widens as for any closed answer"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_closed_answer_keeps_its_reason_and_an_open_one_drops_it() {
        let dir = scratch("reason");
        let mut state = state_with(&[("acme/gated", Status::StillClosed, Some("2027-01-01"), 1)]);
        state.entries[0].last_reason = Some(REASON_REFUSED.to_string());
        let path = write_state(&dir, &state);
        let fetch = canned(routes("acme/gated", 403));
        run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        assert_eq!(
            closed_state::load(&path).unwrap().entries[0]
                .last_reason
                .as_deref(),
            Some(REASON_GATED)
        );
        let mut open = state_with(&[("acme/open", Status::StillClosed, Some("2027-01-01"), 1)]);
        open.entries[0].last_reason = Some(REASON_GATED.to_string());
        let path = write_state(&dir, &open);
        let fetch = canned(routes("acme/open", 200));
        run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        assert_eq!(
            closed_state::load(&path).unwrap().entries[0].last_reason,
            None
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_still_closed_repository_moves_to_its_next_check() {
        let dir = scratch("closed");
        let state = state_with(&[("acme/gated", Status::NotChecked, Some("2027-01-01"), 0)]);
        let path = write_state(&dir, &state);
        let fetch = canned(routes("acme/gated", 401));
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
        let fetch = canned(routes("acme/gated", 403));
        run(
            &fetch,
            &options(&path, None, "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        let requests = fetch.requests.borrow();
        assert_eq!(
            requests.len(),
            2,
            "only the due repository is asked: metadata, then its first file"
        );
        assert_eq!(requests[0].0, api_url("acme/gated"));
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
        let fetch = canned(routes("acme/open", 200));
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
        let fetch = canned(
            [
                routes("acme/busy", 429),
                routes("acme/down", 503),
                routes("acme/gone", 502),
            ]
            .concat(),
        );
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
        assert!(report.text.contains("server error (HTTP 502)"));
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
            api_url("acme/net").as_str(),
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
        let fetch = canned(routes("acme/late", 401));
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
        let fetch = canned(routes("acme/gated", 401));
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
            once: None,
            closer: None,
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
        let fetch = canned([routes("acme/open", 200), routes("acme/closed", 401)].concat());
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
        let fetch = canned(routes("acme/open", 200));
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
        let fetch = canned(routes("acme/gated", 401));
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
        let fetch = canned(routes("acme/max", 401));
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
        let fetch = canned(routes("acme/far", 401));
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

    /// The state file a fixed run leaves, byte for byte, and the report it prints. Both were
    /// captured before the state store became a trait, so a change to how the file is written
    /// or updated fails this test.
    const GOLDEN_STATE: &str = "{\n  \"entries\": [\n    {\n      \"categories\": [\n        \"MT-EXEC-DESERIALISE\"\n      ],\n      \"checks_done\": 1,\n      \"first_closed\": \"2026-12-25\",\n      \"last_checked\": \"2027-01-01\",\n      \"last_reason\": \"not_found\",\n      \"last_status\": \"still-closed\",\n      \"next_due\": \"2027-01-08\",\n      \"reason_closed\": \"gated-auto\",\n      \"repo\": \"acme/gone\"\n    },\n    {\n      \"categories\": [\n        \"MT-EXEC-DESERIALISE\"\n      ],\n      \"checks_done\": 3,\n      \"first_closed\": \"2026-12-25\",\n      \"last_checked\": null,\n      \"last_reason\": null,\n      \"last_status\": \"still-closed\",\n      \"next_due\": \"2027-02-01\",\n      \"reason_closed\": \"gated-auto\",\n      \"repo\": \"acme/later\"\n    },\n    {\n      \"categories\": [\n        \"MT-EXEC-DESERIALISE\"\n      ],\n      \"checks_done\": 0,\n      \"first_closed\": \"2026-12-25\",\n      \"last_checked\": \"2027-01-01\",\n      \"last_reason\": null,\n      \"last_status\": \"open\",\n      \"next_due\": null,\n      \"reason_closed\": \"gated-auto\",\n      \"repo\": \"acme/open\"\n    }\n  ],\n  \"format\": \"mti-recheck-closed/1\"\n}\n";
    const GOLDEN_REPORT: &str = "recheck-closed: 3 repositories in the state, 2 due on or before 2027-01-01\nopen: 1, still closed: 1, could not check: 0 (retried tomorrow)\nwaiting for a scan: 1\n  opened: acme/open";

    #[test]
    fn a_fixed_run_leaves_the_state_file_with_the_same_bytes() {
        let dir = scratch("golden");
        let state = state_with(&[
            ("acme/gone", Status::NotChecked, Some("2027-01-01"), 0),
            ("acme/open", Status::NotChecked, Some("2027-01-01"), 0),
            ("acme/later", Status::StillClosed, Some("2027-02-01"), 3),
        ]);
        let path = write_state(&dir, &state);
        let mut recorded = routes("acme/gone", 404);
        recorded.extend(routes("acme/open", 200));
        let opened = dir.join("opened.json");
        let report = run(
            &canned(recorded),
            &options(&path, Some(&opened), "2027-01-01"),
            Pacing::NONE,
            None,
        )
        .unwrap();
        let text: Vec<&str> = report
            .text
            .lines()
            .filter(|line| !line.starts_with("opened list:"))
            .collect();
        assert_eq!(text.join("\n"), GOLDEN_REPORT);
        assert_eq!(fs::read_to_string(&path).unwrap(), GOLDEN_STATE);
        let _ = fs::remove_dir_all(&dir);
    }
}
