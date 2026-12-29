//! The `mti` command line. Its output is plain text, and every failure
//! prints a reason and the path that caused it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::added;
use crate::build;
use crate::collect::fetch::{Fetch, Http, Retrying, RETRY_BUDGET, RETRY_WAITS};
use crate::collect::{self, closed, closed_state, recheck};
use crate::date::{stamp_on, Date};
use crate::drift;
use crate::migrate;
use crate::record::{self, FirstSeen};
use crate::stix;
use crate::taxonomy::Taxonomy;
use crate::validate::{self, Loaded};
use crate::Problem;

pub const USAGE: &str = "usage: mti validate [--root DIR] [--changed-since REV]\n       mti build [--root DIR] [--check]\n       mti stix [--root DIR] [--check]\n       mti added [--root DIR]\n       mti migrate --private DIR [--root DIR] [--at YYYY-MM-DDTHH:MM:SSZ]\n       mti regenerate [--root DIR]\n       mti collect [--root DIR] [--since YYYY-MM-DD] [--tickets FILE] [--clawhub-slugs FILE] [--held DIR] [--private DIR]\n       mti recheck [--root DIR] [--limit N]\n       mti recheck-closed --state FILE [--opened FILE] [--on-opened PROGRAM] [--today YYYY-MM-DD] [--once FILE]\n       mti recheck-closed seed --tickets FILE --state FILE --on YYYY-MM-DD";

/// The options of a day's probe of the closed repositories.
#[derive(Debug, PartialEq, Eq)]
struct ProbeArgs {
    state: PathBuf,
    opened: Option<PathBuf>,
    on_opened: Option<PathBuf>,
    today: Option<Date>,
    once: Option<PathBuf>,
}

/// The options of the one-time seeding from the audit tickets.
#[derive(Debug, PartialEq, Eq)]
struct SeedArgs {
    tickets: PathBuf,
    state: PathBuf,
    on: Date,
}

const TAXONOMY_PATH: &str = "taxonomy/categories.toml";
const README: &str = "README.md";
const STAGING: &str = ".mti-staging";
const STIX_PATH: &str = "dist/stix.json";

/// How far back `collect` looks when no `--since` is given.
const DEFAULT_WINDOW_DAYS: i64 = 14;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Validate {
        root: PathBuf,
        changed_since: Option<String>,
    },
    Build {
        root: PathBuf,
        check: bool,
    },
    Collect {
        root: PathBuf,
        since: Option<Date>,
        tickets: Option<PathBuf>,
        clawhub_slugs: Option<PathBuf>,
        held: Option<PathBuf>,
        private: Option<PathBuf>,
    },
    Stix {
        root: PathBuf,
        check: bool,
    },
    Added {
        root: PathBuf,
    },
    Recheck {
        root: PathBuf,
        limit: Option<usize>,
    },
    Migrate {
        root: PathBuf,
        private: PathBuf,
        at: Option<FirstSeen>,
    },
    Regenerate {
        root: PathBuf,
    },
    RecheckClosed(ProbeArgs),
    SeedClosed(SeedArgs),
}

/// Runs one command. Returns the process exit code: 0 for success, 1 for a
/// failed check or build, and 2 for a usage error.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let command = match parse(args) {
        Ok(command) => command,
        Err(reason) => {
            return say(err, &format!("error: {reason}\n{USAGE}"), 2);
        }
    };
    match command {
        Command::Validate {
            root,
            changed_since,
        } => validate_command(&root, changed_since.as_deref(), out, err),
        Command::Build { root, check } => build_command(&root, check, out, err),
        Command::Collect {
            root,
            since,
            tickets,
            clawhub_slugs,
            held,
            private,
        } => collect_command(
            &root,
            since,
            tickets,
            clawhub_slugs,
            held,
            private,
            out,
            err,
        ),
        Command::Stix { root, check } => stix_command(&root, check, out, err),
        Command::Added { root } => added_command(&root, out, err),
        Command::Migrate { root, private, at } => migrate_command(&root, &private, at, out, err),
        Command::Regenerate { root } => match drift::regenerate(&root) {
            Ok(changed) => say(out, &format!("Rewrote {changed} records."), 0),
            Err(reason) => say(err, &format!("error: {reason}"), 1),
        },
        Command::Recheck { root, limit } => recheck_command(&root, limit, out, err),
        Command::RecheckClosed(args) => recheck_closed_command(&args, out, err),
        Command::SeedClosed(args) => seed_closed_command(&args, out, err),
    }
}

fn parse(args: &[String]) -> Result<Command, String> {
    let (name, rest) = args
        .split_first()
        .ok_or_else(|| "no command given".to_string())?;
    if name == "recheck-closed" {
        return parse_recheck_closed(rest);
    }
    let mut root = PathBuf::from(".");
    let mut check = false;
    let mut since = None;
    let mut tickets = None;
    let mut clawhub_slugs = None;
    let mut held = None;
    let mut limit = None;
    let mut changed_since = None;
    let mut private = None;
    let mut at = None;
    let mut iter = rest.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--root" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--root needs a folder".to_string())?;
                root = PathBuf::from(value);
            }
            "--check" if name == "build" || name == "stix" => check = true,
            "--since" if name == "collect" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--since needs a date".to_string())?;
                since = Some(Date::parse(value).map_err(|e| format!("--since: {e}"))?);
            }
            "--tickets" if name == "collect" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--tickets needs a file".to_string())?;
                tickets = Some(PathBuf::from(value));
            }
            "--clawhub-slugs" if name == "collect" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--clawhub-slugs needs a file".to_string())?;
                clawhub_slugs = Some(PathBuf::from(value));
            }
            "--held" if name == "collect" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--held needs a folder".to_string())?;
                held = Some(PathBuf::from(value));
            }
            "--private" if name == "migrate" || name == "collect" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--private needs a folder".to_string())?;
                private = Some(PathBuf::from(value));
            }
            "--at" if name == "migrate" => {
                let value = iter.next().ok_or_else(|| "--at needs a time".to_string())?;
                at = Some(record::parse_stamp(value).map_err(|e| format!("--at: {e}"))?);
            }
            "--changed-since" if name == "validate" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--changed-since needs a git revision".to_string())?;
                changed_since = Some(value.clone());
            }
            "--limit" if name == "recheck" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--limit needs a number".to_string())?;
                let count: usize = value
                    .parse()
                    .map_err(|_| format!("--limit needs a whole number, not '{value}'"))?;
                if count == 0 {
                    return Err("--limit must be at least 1".to_string());
                }
                limit = Some(count);
            }
            other => return Err(format!("unknown option '{other}'")),
        }
    }
    match name.as_str() {
        "validate" => Ok(Command::Validate {
            root,
            changed_since,
        }),
        "build" => Ok(Command::Build { root, check }),
        "collect" => Ok(Command::Collect {
            root,
            since,
            tickets,
            clawhub_slugs,
            held,
            private,
        }),
        "stix" => Ok(Command::Stix { root, check }),
        "added" => Ok(Command::Added { root }),
        "migrate" => Ok(Command::Migrate {
            root,
            private: private.ok_or_else(|| "migrate needs --private".to_string())?,
            at,
        }),
        "regenerate" => Ok(Command::Regenerate { root }),
        "recheck" => Ok(Command::Recheck { root, limit }),
        other => Err(format!("unknown command '{other}'")),
    }
}

/// Reads the options of `recheck-closed` and of its `seed` form.
fn parse_recheck_closed(args: &[String]) -> Result<Command, String> {
    let (seeding, rest) = match args.first().map(String::as_str) {
        Some("seed") => (true, &args[1..]),
        _ => (false, args),
    };
    let mut state = None;
    let mut opened = None;
    let mut on_opened = None;
    let mut today = None;
    let mut once = None;
    let mut tickets = None;
    let mut on = None;
    let mut index = 0;
    while index < rest.len() {
        let flag = rest[index].as_str();
        let value = || {
            rest.get(index + 1)
                .ok_or_else(|| format!("{flag} needs a value"))
        };
        match (seeding, flag) {
            (false, "--state") | (true, "--state") => state = Some(PathBuf::from(value()?)),
            (false, "--opened") => opened = Some(PathBuf::from(value()?)),
            (false, "--once") => once = Some(PathBuf::from(value()?)),
            (false, "--on-opened") => on_opened = Some(PathBuf::from(value()?)),
            (false, "--today") => {
                today = Some(Date::parse(value()?).map_err(|e| format!("--today: {e}"))?);
            }
            (true, "--tickets") => tickets = Some(PathBuf::from(value()?)),
            (true, "--on") => on = Some(Date::parse(value()?).map_err(|e| format!("--on: {e}"))?),
            _ => return Err(format!("unknown option '{flag}'")),
        }
        index += 2;
    }
    let state = state.ok_or_else(|| "recheck-closed needs --state FILE".to_string())?;
    if seeding {
        let tickets = tickets.ok_or_else(|| "seed needs --tickets FILE".to_string())?;
        let on = on.ok_or_else(|| "seed needs --on YYYY-MM-DD".to_string())?;
        return Ok(Command::SeedClosed(SeedArgs { tickets, state, on }));
    }
    Ok(Command::RecheckClosed(ProbeArgs {
        state,
        opened,
        on_opened,
        today,
        once,
    }))
}

/// Reads the repositories named by `--once`, one per line. A blank line is
/// skipped; any other line must be a repository id.
fn read_once_list(path: &Path) -> Result<BTreeSet<String>, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("cannot read the --once list {}: {e}", path.display()))?;
    let mut repos = BTreeSet::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if !closed_state::valid_repo(line) {
            return Err(format!(
                "{}: '{line}' is not a repository id",
                path.display()
            ));
        }
        repos.insert(line.to_string());
    }
    if repos.is_empty() {
        return Err(format!(
            "the --once list {} names no repository",
            path.display()
        ));
    }
    Ok(repos)
}

/// The pause between requests for a one-off pass: one request every three seconds.
const ONCE_PACING: recheck::Pacing = recheck::Pacing {
    pause: std::time::Duration::from_secs(3),
    retry_wait: std::time::Duration::from_secs(60),
};

/// The ticket closer's Access service token. A run with a scan hook closes tickets, so it
/// needs both halves. A run without one closes nothing and may have neither. Half a
/// credential is always refused.
fn closer_credentials(
    client_id: Option<String>,
    client_secret: Option<String>,
    scanning: bool,
) -> Result<Option<(String, String)>, String> {
    let set = |half: Option<String>| half.filter(|value| !value.trim().is_empty());
    match (set(client_id), set(client_secret)) {
        (Some(id), Some(secret)) => Ok(Some((id, secret))),
        (None, None) if !scanning => Ok(None),
        _ => Err(
            "CF_ACCESS_CLIENT_ID and CF_ACCESS_CLIENT_SECRET must both be set; the ticket closer needs them"
                .to_string(),
        ),
    }
}

fn recheck_closed_command(args: &ProbeArgs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let token = std::env::var("HF_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());
    let close = match closer_credentials(
        std::env::var("CF_ACCESS_CLIENT_ID").ok(),
        std::env::var("CF_ACCESS_CLIENT_SECRET").ok(),
        args.on_opened.is_some(),
    ) {
        Ok(close) => close,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    let close_refs = close
        .as_ref()
        .map(|(id, secret)| (id.as_str(), secret.as_str()));
    recheck_closed_with(&Http::new(), token.as_deref(), close_refs, args, out, err)
}

/// `recheck-closed` with its fetcher, token and ticket closer given, so tests
/// run it against recorded answers. The token and the secret are never printed.
fn recheck_closed_with(
    fetch: &dyn Fetch,
    token: Option<&str>,
    close: Option<(&str, &str)>,
    args: &ProbeArgs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let today = match args.today.map_or_else(Date::today_utc, Ok) {
        Ok(today) => today,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    let Some(token) = token else {
        return say(
            err,
            "error: HF_TOKEN is not set; the recheck needs a Hugging Face token in the environment",
            1,
        );
    };
    let program = args.on_opened.clone().map(|program| closed::ProgramHook {
        program,
        timeout: closed::HOOK_TIMEOUT,
    });
    let hook = program.as_ref().map(|hook| hook as &dyn closed::Hook);
    let once = match args.once.as_deref().map(read_once_list).transpose() {
        Ok(once) => once,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    let pacing = if once.is_some() {
        ONCE_PACING
    } else {
        recheck::Pacing::LIVE
    };
    let closer = close.map(|(client_id, client_secret)| closed::Closer {
        url: closed::CLOSE_URL,
        client_id,
        client_secret,
    });
    let options = closed::Options {
        state: &args.state,
        opened: args.opened.as_deref(),
        today,
        token,
        once: once.as_ref(),
        closer,
    };
    match closed::run(fetch, &options, pacing, hook) {
        Ok(report) => say(out, &report.text, report.code),
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

/// Builds the state file from the audit tickets. It never overwrites a state file.
fn seed_closed_command(args: &SeedArgs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let text = match fs::read_to_string(&args.tickets) {
        Ok(text) => text,
        Err(e) => {
            return say(
                err,
                &format!(
                    "error: cannot read the tickets {}: {e}",
                    args.tickets.display()
                ),
                1,
            )
        }
    };
    if args.state.exists() {
        return say(
            err,
            &format!(
                "error: the state file already exists at {}; seeding never overwrites it",
                args.state.display()
            ),
            1,
        );
    }
    let seeded = closed_state::seed_from_tickets(&text, args.on)
        .and_then(|state| closed_state::save(&args.state, &state).map(|()| state.entries.len()));
    match seeded {
        Ok(count) => say(
            out,
            &format!(
                "seeded {count} repositories into {}, first closed {}",
                args.state.display(),
                args.on
            ),
            0,
        ),
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

fn validate_command(
    root: &Path,
    changed_since: Option<&str>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let started = Instant::now();
    let taxonomy = match Taxonomy::load(&root.join(TAXONOMY_PATH)) {
        Ok(taxonomy) => taxonomy,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    let changed = match changed_since.map(|rev| validate::changed_records(root, rev)) {
        Some(Ok(found)) => Some(found),
        Some(Err(reason)) => return say(err, &format!("error: {reason}"), 1),
        None => None,
    };
    let scanned = match &changed {
        None => validate::scan(root, &taxonomy),
        Some(changed) => validate::scan_changed(root, &taxonomy, changed),
    };
    match scanned {
        Ok(mut scanned) => {
            match drift::check(root, changed.as_ref()) {
                Ok(found) => scanned.problems.extend(found),
                Err(reason) => return say(err, &format!("error: {reason}"), 1),
            }
            let code = report_problems(
                err,
                &scanned.problems,
                scanned.count,
                started.elapsed().as_millis(),
            );
            if code != 0 {
                return code;
            }
            say(
                out,
                &format!("Checked {} records: no problems found.", scanned.count),
                0,
            )
        }
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

fn build_command(root: &Path, check: bool, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let taxonomy = match Taxonomy::load(&root.join(TAXONOMY_PATH)) {
        Ok(taxonomy) => taxonomy,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    let readme_path = root.join(README);
    let readme = match fs::read_to_string(&readme_path) {
        Ok(text) => text,
        Err(e) => {
            return say(
                err,
                &format!("error: cannot read {}: {e}", readme_path.display()),
                1,
            )
        }
    };
    let today = match Date::today_utc() {
        Ok(today) => today,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    let staging = root.join(STAGING);
    if let Err(reason) = reset_staging(&staging) {
        return say(err, &format!("error: {reason}"), 1);
    }
    let started = Instant::now();
    let mut sink = build::DirSink::new(staging.clone());
    let streamed = match build::stream_archive(root, &taxonomy, &readme, &mut sink, today) {
        Ok(streamed) => streamed,
        Err(reason) => return discard_staging(&staging, err, &reason),
    };
    if !streamed.problems.is_empty() {
        discard_staging(&staging, err, "the records have problems");
        return report_problems(
            err,
            &streamed.problems,
            streamed.count,
            started.elapsed().as_millis(),
        );
    }
    let rendered = started.elapsed().as_millis();
    if check {
        let (files, problems) = match build::check_staged(root, &staging) {
            Ok(found) => found,
            Err(reason) => return discard_staging(&staging, err, &reason),
        };
        if let Err(reason) = remove_staging(&staging) {
            return say(err, &format!("error: {reason}"), 1);
        }
        if problems.is_empty() {
            return say(
                out,
                &format!(
                    "The generated files match the records ({files} files, rendered in {rendered} ms)."
                ),
                0,
            );
        }
        for problem in &problems {
            say(err, &format!("error: {problem}"), 0);
        }
        return say(
            err,
            &format!("{} generated files are out of date.", problems.len()),
            1,
        );
    }
    match build::install(root, &staging) {
        Ok((written, removed)) => say(
            out,
            &format!(
                "Wrote {written} generated files and removed {removed} stale ones (rendered in {rendered} ms)."
            ),
            0,
        ),
        Err(reason) => discard_staging(&staging, err, &reason),
    }
}

/// Empties the staging folder, so that nothing from an earlier run survives into this one.
fn reset_staging(staging: &Path) -> Result<(), String> {
    if staging.exists() {
        remove_staging(staging)?;
    }
    fs::create_dir_all(staging).map_err(|e| format!("cannot create {}: {e}", staging.display()))
}

fn remove_staging(staging: &Path) -> Result<(), String> {
    fs::remove_dir_all(staging).map_err(|e| format!("cannot remove {}: {e}", staging.display()))
}

/// Reports why the build stopped, and removes the staging folder. A folder that cannot be
/// removed is reported as well, because the next run would otherwise start from stale files.
fn discard_staging(staging: &Path, err: &mut dyn Write, reason: &str) -> i32 {
    let text = match remove_staging(staging) {
        Ok(()) => format!("error: {reason}"),
        Err(removal) => format!("error: {reason}; also {removal}"),
    };
    say(err, &text, 1)
}

#[allow(clippy::too_many_arguments)] // one argument for each command option
fn collect_command(
    root: &Path,
    since: Option<Date>,
    tickets: Option<PathBuf>,
    clawhub_slugs: Option<PathBuf>,
    held: Option<PathBuf>,
    private: Option<PathBuf>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let fetch = Retrying::new(Http::new(), &RETRY_WAITS, RETRY_BUDGET);
    collect_with(
        &fetch,
        root,
        since,
        tickets,
        clawhub_slugs,
        held,
        private,
        out,
        err,
    )
}

/// `collect` with its fetcher given, so the same path runs in tests against recorded responses.
/// The GitHub token is read from GITHUB_TOKEN and is never printed.
#[allow(clippy::too_many_arguments)] // one argument for each option of the command line.
fn collect_with(
    fetch: &dyn Fetch,
    root: &Path,
    since: Option<Date>,
    tickets: Option<PathBuf>,
    clawhub_slugs: Option<PathBuf>,
    held: Option<PathBuf>,
    private: Option<PathBuf>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let today = match Date::today_utc() {
        Ok(today) => today,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    let since = since.unwrap_or_else(|| today.minus_days(DEFAULT_WINDOW_DAYS));
    let options = collect::Options {
        root: root.to_path_buf(),
        since,
        today,
        github_token: std::env::var("GITHUB_TOKEN")
            .ok()
            .filter(|t| !t.trim().is_empty()),
        tickets,
        clawhub_slugs,
        held,
        private,
    };
    match collect::run(fetch, &options) {
        Ok(report) => say(out, &report.text, report.code),
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

fn recheck_command(
    root: &Path,
    limit: Option<usize>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    recheck_with(&Http::new(), root, limit, out, err)
}

/// `recheck` with its fetcher given. The Hugging Face token is read from HF_TOKEN and never printed.
fn recheck_with(
    fetch: &dyn Fetch,
    root: &Path,
    limit: Option<usize>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let today = match Date::today_utc() {
        Ok(today) => today,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    let token = std::env::var("HF_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());
    let scope = recheck::Scope::Today { limit };
    match recheck::run(
        fetch,
        root,
        today,
        token.as_deref(),
        recheck::Pacing::LIVE,
        scope,
    ) {
        Ok(report) => say(out, &report.text, report.code),
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

/// Writes the `added` date, from git history, into every record that lacks one.
fn added_command(root: &Path, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match added::backfill(root) {
        Ok(report) => {
            for name in &report.uncommitted {
                say(
                    err,
                    &format!("warning: {name} is not committed yet, so it has no date"),
                    0,
                );
            }
            say(out, &format!("Dated {} records.", report.dated), 0)
        }
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

fn migrate_command(
    root: &Path,
    private: &Path,
    at: Option<FirstSeen>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let done = at
        .map_or_else(
            || {
                Date::today_utc()
                    .and_then(stamp_on)
                    .and_then(|t| record::parse_stamp(&t))
            },
            Ok,
        )
        .and_then(|at| migrate::run(root, private, &at));
    match done {
        Ok(report) => say(
            out,
            &format!(
                "Migrated {} records; {} were already current.",
                report.moved, report.current
            ),
            0,
        ),
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

/// Writes `dist/stix.json`, or with `--check` reports it when it is out of date.
fn stix_command(root: &Path, check: bool, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let (taxonomy, loaded, code) = match load(root, err) {
        Ok(found) => found,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    if code != 0 {
        return code;
    }
    let text = match stix::render(&loaded.records, &taxonomy) {
        Ok(text) => text,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    let files = BTreeMap::from([(STIX_PATH.to_string(), text)]);
    if check {
        let stale = build::check(root, &files);
        if stale.is_empty() {
            return say(out, "The STIX bundle matches the records.", 0);
        }
        for problem in &stale {
            say(err, &format!("error: {problem}"), 0);
        }
        return say(err, "The STIX bundle is out of date.", 1);
    }
    match build::write(root, &files) {
        Ok(count) => say(
            out,
            &format!("Wrote {count} file(s) for the STIX bundle."),
            0,
        ),
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

fn load(root: &Path, err: &mut dyn Write) -> Result<(Taxonomy, Loaded, i32), String> {
    let started = Instant::now();
    let taxonomy = Taxonomy::load(&root.join(TAXONOMY_PATH))?;
    let loaded = validate::load(root, &taxonomy)?;
    let code = report_problems(
        err,
        &loaded.problems,
        loaded.records.len(),
        started.elapsed().as_millis(),
    );
    Ok((taxonomy, loaded, code))
}

/// Prints every problem and a summary line. Returns 0 when there are none, and 1 otherwise.
fn report_problems(err: &mut dyn Write, problems: &[Problem], count: usize, checked: u128) -> i32 {
    if problems.is_empty() {
        return 0;
    }
    for problem in problems {
        say(err, &format!("error: {problem}"), 0);
    }
    let text = format!(
        "{} problems found in {count} records (checked in {checked} ms). Fix them and run again.",
        problems.len()
    );
    say(err, &text, 0);
    1
}

/// Writes one line and returns `code`. A failed write turns a success into
/// exit code 1, so a broken pipe is never reported as a clean run.
fn say(stream: &mut dyn Write, text: &str, code: i32) -> i32 {
    match writeln!(stream, "{text}") {
        Ok(()) => code,
        Err(_) => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::fetch::canned::Canned;

    struct Broken;

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("closed"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|p| p.to_string()).collect()
    }

    fn run_capture(parts: &[&str]) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run(&argv(parts), &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn parses_each_command() {
        assert_eq!(
            parse(&argv(&[
                "migrate",
                "--private",
                "p",
                "--at",
                "2026-12-29T00:00:00Z"
            ]))
            .unwrap(),
            Command::Migrate {
                root: ".".into(),
                private: "p".into(),
                at: record::parse_stamp("2026-12-29T00:00:00Z").ok(),
            }
        );
        assert_eq!(
            parse(&argv(&["regenerate"])).unwrap(),
            Command::Regenerate { root: ".".into() }
        );
        for bad in [
            &["migrate"][..],
            &["migrate", "--private"],
            &["migrate", "--at"],
            &["migrate", "--at", "x"],
        ] {
            assert!(parse(&argv(bad)).is_err());
        }
        assert_eq!(
            parse(&argv(&["validate"])).unwrap(),
            Command::Validate {
                root: PathBuf::from("."),
                changed_since: None
            }
        );
        assert_eq!(
            parse(&argv(&["build", "--root", "/x", "--check"])).unwrap(),
            Command::Build {
                root: PathBuf::from("/x"),
                check: true
            }
        );
    }

    #[test]
    fn refuses_bad_usage() {
        assert!(parse(&argv(&[])).unwrap_err().contains("no command"));
        assert!(parse(&argv(&["launch"]))
            .unwrap_err()
            .contains("unknown command"));
        assert!(parse(&argv(&["validate", "--check"]))
            .unwrap_err()
            .contains("unknown option"));
        assert!(parse(&argv(&["build", "--root"]))
            .unwrap_err()
            .contains("needs a folder"));
        assert!(parse(&argv(&["build", "--loud"]))
            .unwrap_err()
            .contains("unknown option"));
    }

    #[test]
    fn a_usage_error_exits_two_and_prints_usage() {
        let (code, out, err) = run_capture(&["nothing"]);
        assert_eq!(code, 2);
        assert!(out.is_empty());
        assert!(err.contains("usage: mti validate"));
    }

    #[test]
    fn a_missing_archive_exits_one_with_a_reason() {
        let (code, _, err) = run_capture(&["validate", "--root", "/nonexistent/mti-cli-test"]);
        assert_eq!(code, 1);
        assert!(err.contains("error:"));
    }

    #[test]
    fn a_broken_output_stream_is_not_a_success() {
        let mut out = Broken;
        let mut err = Vec::new();
        let code = run(
            &argv(&["validate", "--root", "/nonexistent/mti-cli-test"]),
            &mut out,
            &mut err,
        );
        assert_eq!(code, 1);
        assert_eq!(say(&mut Broken, "x", 0), 1);
    }

    #[test]
    fn validate_with_an_unknown_revision_fails_loud() {
        let root = env!("CARGO_MANIFEST_DIR");
        let (code, _, err) =
            run_capture(&["validate", "--root", root, "--changed-since", "no-such-rev"]);
        assert_eq!(code, 1);
        assert!(
            err.contains("could not list the changes since no-such-rev"),
            "{err}"
        );
    }

    #[test]
    fn migrate_and_regenerate_report_what_they_did() {
        let root = scratch_archive("mig");
        let at = root.to_str().unwrap();
        let private = root.join("private");
        let to = private.to_str().unwrap();
        let (code, out, _) = run_capture(&["migrate", "--root", at, "--private", to]);
        assert_eq!((code, out.contains("Migrated")), (0, true), "{out}");
        let (code, out, _) = run_capture(&["regenerate", "--root", at]);
        assert_eq!((code, out.contains("Rewrote 0")), (0, true), "{out}");
        let none = root.join("none");
        let none = none.to_str().unwrap();
        assert_eq!(
            run_capture(&["migrate", "--root", none, "--private", to]).0,
            1
        );
        assert_eq!(run_capture(&["regenerate", "--root", none]).0, 1);
    }

    #[test]
    fn the_real_archive_validates_when_run_from_its_root() {
        let root = env!("CARGO_MANIFEST_DIR");
        let (code, out, err) = run_capture(&["validate", "--root", root]);
        assert!(code == 0 || code == 1, "unexpected code {code}: {err}");
        assert!(!out.is_empty() || !err.is_empty());
    }

    #[test]
    fn parses_collect_and_recheck() {
        assert_eq!(
            parse(&argv(&["collect"])).unwrap(),
            Command::Collect {
                root: PathBuf::from("."),
                since: None,
                tickets: None,
                clawhub_slugs: None,
                held: None,
                private: None
            }
        );
        assert_eq!(
            parse(&argv(&[
                "collect",
                "--root",
                "/x",
                "--since",
                "2026-12-11",
                "--tickets",
                "t.json"
            ]))
            .unwrap(),
            Command::Collect {
                root: PathBuf::from("/x"),
                since: Some(Date::parse("2026-12-11").unwrap()),
                tickets: Some(PathBuf::from("t.json")),
                clawhub_slugs: None,
                held: None,
                private: None
            }
        );
        assert_eq!(
            parse(&argv(&["recheck", "--root", "/y"])).unwrap(),
            Command::Recheck {
                root: PathBuf::from("/y"),
                limit: None
            }
        );
    }

    #[test]
    fn refuses_bad_collect_and_recheck_options() {
        assert!(parse(&argv(&["collect", "--since"]))
            .unwrap_err()
            .contains("needs a date"));
        assert!(parse(&argv(&["collect", "--since", "soon"]))
            .unwrap_err()
            .contains("--since"));
        assert!(parse(&argv(&["collect", "--tickets"]))
            .unwrap_err()
            .contains("needs a file"));
        assert!(parse(&argv(&["collect", "--check"]))
            .unwrap_err()
            .contains("unknown option"));
        assert!(parse(&argv(&["recheck", "--since", "2026-01-01"]))
            .unwrap_err()
            .contains("unknown option"));
        assert!(parse(&argv(&["recheck", "--root"]))
            .unwrap_err()
            .contains("needs a folder"));
    }

    #[test]
    fn collect_and_recheck_refuse_a_missing_archive_without_the_network() {
        let (code, _, err) = run_capture(&["collect", "--root", "/nonexistent/mti-collect-cli"]);
        assert_eq!(code, 1);
        assert!(err.contains("cannot read the category file"), "{err}");
        let (code, _, err) = run_capture(&["recheck", "--root", "/nonexistent/mti-recheck-cli"]);
        assert_eq!(code, 1);
        assert!(err.contains("error:"));
    }

    fn scratch_archive(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mti-cli-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("taxonomy")).unwrap();
        fs::create_dir_all(dir.join("records")).unwrap();
        fs::copy(
            concat!(env!("CARGO_MANIFEST_DIR"), "/taxonomy/categories.toml"),
            dir.join(TAXONOMY_PATH),
        )
        .unwrap();
        fs::write(dir.join(README), README_TEXT).unwrap();
        dir
    }

    const README_TEXT: &str =
        "# Archive\n\n<!-- BEGIN:generated -->\nold\n<!-- END:generated -->\n";

    #[test]
    fn collect_with_no_answers_names_every_failed_source_and_exits_three() {
        use crate::collect::fetch::canned::Canned;
        let dir = scratch_archive("collect-empty");
        let fetch = Canned::new(vec![]);
        let mut out = Vec::new();
        let mut err = Vec::new();
        let since = Some(Date::parse("2026-12-11").unwrap());
        let code = collect_with(
            &fetch, &dir, since, None, None, None, None, &mut out, &mut err,
        );
        assert_eq!(code, 3);
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("FAILED"), "{text}");
        assert!(text.contains("window from 2026-12-11"));
        assert!(!fetch.requests.borrow().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn collect_with_the_default_window_and_a_broken_archive() {
        use crate::collect::fetch::canned::Canned;
        let dir = scratch_archive("collect-broken");
        fs::create_dir_all(dir.join("records/2026-11")).unwrap();
        fs::write(dir.join("records/2026-11/bad.md"), "no header").unwrap();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = collect_with(
            &Canned::new(vec![]),
            &dir,
            None,
            None,
            None,
            None,
            None,
            &mut out,
            &mut err,
        );
        assert_eq!(code, 1);
        assert!(String::from_utf8(err)
            .unwrap()
            .contains("nothing is collected"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn recheck_with_an_empty_archive_reports_nothing_to_do() {
        use crate::collect::fetch::canned::Canned;
        let dir = scratch_archive("recheck-empty");
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = recheck_with(&Canned::new(vec![]), &dir, None, &mut out, &mut err);
        assert_eq!(code, 0);
        assert!(String::from_utf8(out)
            .unwrap()
            .starts_with("recheck: bucket "));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_report_write_is_not_a_success() {
        use crate::collect::fetch::canned::Canned;
        let dir = scratch_archive("recheck-broken-out");
        let mut out = Broken;
        let mut err = Vec::new();
        let code = recheck_with(&Canned::new(vec![]), &dir, None, &mut out, &mut err);
        assert_eq!(code, 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_recheck_on_a_broken_archive_is_an_error() {
        use crate::collect::fetch::canned::Canned;
        let dir = scratch_archive("recheck-broken");
        fs::create_dir_all(dir.join("records/2026-11")).unwrap();
        fs::write(dir.join("records/2026-11/bad.md"), "no header").unwrap();
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert_eq!(
            recheck_with(&Canned::new(vec![]), &dir, None, &mut out, &mut err),
            1
        );
        let reason = String::from_utf8(err).unwrap();
        assert!(reason.contains("problems"), "{reason}");
        let _ = fs::remove_dir_all(&dir);
    }

    const CLI_TICKETS: &str = r#"{"format":"mti-ticket/2","run_date":"2026-12-25","source":"archive","tickets":[{"source":"archive","kind":"gated_model","subject":"acme/gated","categories":["MT-EXEC-DESERIALISE"],"priority":"low","reason":"repo is gated on the Hub (manual access); request access to scan it; referenced by 1 archive record"},{"source":"archive","kind":"disabled","subject":"acme/off","categories":["MT-EXEC-DESERIALISE"],"priority":"low","reason":"repo is disabled on the Hub; it cannot be fetched; referenced by 1 archive record"}]}"#;

    fn closed_fixture(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("mti-cli-closed-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_ticket_closer_needs_both_halves_of_its_service_token() {
        assert_eq!(
            closer_credentials(Some("id".into()), Some("secret".into()), true).unwrap(),
            Some(("id".to_string(), "secret".to_string()))
        );
        assert!(closer_credentials(None, Some("secret".into()), false)
            .unwrap_err()
            .contains("must both be set"));
        assert!(closer_credentials(Some("id".into()), None, false)
            .unwrap_err()
            .contains("must both be set"));
        assert!(closer_credentials(Some("  ".into()), Some("secret".into()), false).is_err());
        assert!(closer_credentials(Some("id".into()), Some(String::new()), false).is_err());
        assert!(closer_credentials(None, None, true).is_err());
        assert_eq!(closer_credentials(None, None, false).unwrap(), None);
        let empty = closer_credentials(Some(String::new()), Some("  ".into()), false);
        assert_eq!(empty.unwrap(), None);
    }

    #[test]
    fn the_once_list_names_repositories_one_per_line() {
        let dir = closed_fixture("once-list");
        let good = dir.join("good.txt");
        fs::write(&good, "acme/one\n\n acme/two \n").unwrap();
        let repos: Vec<String> = read_once_list(&good).unwrap().into_iter().collect();
        assert_eq!(repos, vec!["acme/one".to_string(), "acme/two".to_string()]);
        let bad = dir.join("bad.txt");
        fs::write(&bad, "not a repo\n").unwrap();
        assert!(read_once_list(&bad)
            .unwrap_err()
            .contains("is not a repository id"));
        let empty = dir.join("empty.txt");
        fs::write(&empty, "\n").unwrap();
        assert!(read_once_list(&empty)
            .unwrap_err()
            .contains("names no repository"));
        assert!(read_once_list(&dir.join("missing.txt"))
            .unwrap_err()
            .contains("cannot read the --once list"));
        let _ = fs::remove_dir_all(&dir);
    }

    fn probe_args(state: &Path, opened: Option<&Path>, on_opened: Option<&Path>) -> ProbeArgs {
        ProbeArgs {
            state: state.to_path_buf(),
            opened: opened.map(Path::to_path_buf),
            on_opened: on_opened.map(Path::to_path_buf),
            today: Some(Date::parse("2027-01-01").unwrap()),
            once: None,
        }
    }

    /// The metadata of a repository with one file, as the Hub lists it.
    const SIB: &str = r#"{"siblings":[{"rfilename":"config.json"}]}"#;

    fn seeded_state(path: &Path) {
        let state =
            closed_state::seed_from_tickets(CLI_TICKETS, Date::parse("2026-12-25").unwrap())
                .unwrap();
        closed_state::save(path, &state).unwrap();
    }

    #[test]
    fn parses_the_closed_recheck_and_its_seed() {
        assert_eq!(
            parse(&argv(&["recheck-closed", "--state", "s.json"])).unwrap(),
            Command::RecheckClosed(ProbeArgs {
                state: "s.json".into(),
                opened: None,
                on_opened: None,
                today: None,
                once: None
            })
        );
        assert_eq!(
            parse(&argv(&[
                "recheck-closed",
                "--state",
                "s",
                "--once",
                "list.txt"
            ]))
            .unwrap(),
            Command::RecheckClosed(ProbeArgs {
                state: "s".into(),
                opened: None,
                on_opened: None,
                today: None,
                once: Some("list.txt".into())
            })
        );
        assert_eq!(
            parse(&argv(&[
                "recheck-closed",
                "--state",
                "s",
                "--opened",
                "o",
                "--on-opened",
                "hook",
                "--today",
                "2027-01-01"
            ]))
            .unwrap(),
            Command::RecheckClosed(ProbeArgs {
                state: "s".into(),
                opened: Some("o".into()),
                on_opened: Some("hook".into()),
                today: Some(Date::parse("2027-01-01").unwrap()),
                once: None
            })
        );
        assert_eq!(
            parse(&argv(&[
                "recheck-closed",
                "seed",
                "--tickets",
                "t",
                "--state",
                "s",
                "--on",
                "2026-12-25"
            ]))
            .unwrap(),
            Command::SeedClosed(SeedArgs {
                tickets: "t".into(),
                state: "s".into(),
                on: Date::parse("2026-12-25").unwrap()
            })
        );
    }

    #[test]
    fn refuses_bad_closed_recheck_options() {
        let msg = |parts: &[&str]| parse(&argv(parts)).unwrap_err();
        assert!(msg(&["recheck-closed"]).contains("needs --state"));
        assert!(msg(&["recheck-closed", "--state"]).contains("needs a value"));
        assert!(
            msg(&["recheck-closed", "--state", "s", "--loud"]).contains("unknown option '--loud'")
        );
        assert!(
            msg(&["recheck-closed", "--state", "s", "--today", "2027-02-30"]).contains("--today:")
        );
        assert!(
            msg(&["recheck-closed", "--state", "s", "--tickets", "t"]).contains("unknown option")
        );
        assert!(msg(&["recheck-closed", "--state", "s", "--on"]).contains("unknown option"));
        assert!(msg(&[
            "recheck-closed",
            "seed",
            "--state",
            "s",
            "--on",
            "2026-12-25"
        ])
        .contains("needs --tickets"));
        assert!(
            msg(&["recheck-closed", "seed", "--tickets", "t", "--state", "s"])
                .contains("needs --on")
        );
        assert!(msg(&[
            "recheck-closed",
            "seed",
            "--tickets",
            "t",
            "--state",
            "s",
            "--on",
            "x"
        ])
        .contains("--on:"));
        assert!(msg(&[
            "recheck-closed",
            "seed",
            "--tickets",
            "t",
            "--state",
            "s",
            "--on",
            "2026-12-25",
            "--on-opened",
            "h"
        ])
        .contains("unknown option"));
        assert!(msg(&["recheck-closed", "seed", "--state"]).contains("needs a value"));
        assert!(msg(&[
            "recheck-closed",
            "seed",
            "--state",
            "s",
            "--on",
            "2026-12-25",
            "--tickets"
        ])
        .contains("needs a value"));
    }

    #[test]
    fn seeding_writes_a_state_once_and_refuses_to_overwrite_it() {
        let dir = closed_fixture("seed");
        let tickets = dir.join("tickets.json");
        fs::write(&tickets, CLI_TICKETS).unwrap();
        let state = dir.join("closed.json");
        let state_arg = state.to_string_lossy().into_owned();
        let tickets_arg = tickets.to_string_lossy().into_owned();
        let seed = |tickets: &str| {
            run_capture(&[
                "recheck-closed",
                "seed",
                "--tickets",
                tickets,
                "--state",
                &state_arg,
                "--on",
                "2026-12-25",
            ])
        };
        let (code, out, err) = seed(&tickets_arg);
        assert_eq!(code, 0, "{err}");
        assert!(out.contains("seeded 2 repositories"), "{out}");
        assert!(state.exists());
        let (code, _, err) = seed(&tickets_arg);
        assert_eq!(code, 1);
        assert!(err.contains("seeding never overwrites it"), "{err}");
        let (code, _, err) = seed("/nonexistent/mti-tickets.json");
        assert_eq!(code, 1);
        assert!(err.contains("cannot read the tickets"), "{err}");
        let bad = dir.join("bad.json");
        fs::write(&bad, "{").unwrap();
        let bad_arg = bad.to_string_lossy().into_owned();
        fs::remove_file(&state).unwrap();
        let (code, _, err) = seed(&bad_arg);
        assert_eq!(code, 1);
        assert!(err.contains("not valid JSON"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_closed_recheck_needs_a_token_and_says_so() {
        let dir = closed_fixture("token");
        let args = probe_args(&dir.join("closed.json"), None, None);
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert_eq!(
            recheck_closed_with(&Canned::new(vec![]), None, None, &args, &mut out, &mut err),
            1
        );
        let reason = String::from_utf8(err).unwrap();
        assert!(reason.contains("HF_TOKEN is not set"), "{reason}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_state_file_is_reported_and_stops_the_closed_recheck() {
        let dir = closed_fixture("missing");
        let args = ProbeArgs {
            state: dir.join("absent.json"),
            opened: None,
            on_opened: None,
            today: None,
            once: None,
        };
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = recheck_closed_with(
            &Canned::new(vec![]),
            Some("tok"),
            None,
            &args,
            &mut out,
            &mut err,
        );
        assert_eq!(code, 1);
        let reason = String::from_utf8(err).unwrap();
        assert!(reason.contains("cannot read the state file"), "{reason}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_closed_recheck_probes_the_due_repositories_and_never_prints_the_token() {
        let dir = closed_fixture("probe");
        let state = dir.join("closed.json");
        seeded_state(&state);
        let fetch = Canned::new(vec![
            ("https://huggingface.co/api/models/acme/gated", 200, SIB),
            ("https://huggingface.co/acme/gated/", 403, ""),
            ("https://huggingface.co/api/models/acme/off", 200, SIB),
            ("https://huggingface.co/acme/off/", 401, ""),
        ]);
        let args = probe_args(&state, None, None);
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = recheck_closed_with(
            &fetch,
            Some("secret-token-value"),
            None,
            &args,
            &mut out,
            &mut err,
        );
        let text = String::from_utf8(out).unwrap();
        assert_eq!(code, 0, "{}", String::from_utf8_lossy(&err));
        assert!(text.contains("still closed: 2"), "{text}");
        assert!(
            !text.contains("secret-token-value"),
            "the token is never printed"
        );
        let after = closed_state::load(&state).unwrap();
        assert!(after
            .entries
            .iter()
            .all(|e| e.status == closed_state::Status::StillClosed));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_opened_repository_goes_to_the_hook_and_onto_the_list() {
        let _spawn = crate::collect::closed::SPAWN_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let dir = closed_fixture("hook");
        let state = dir.join("closed.json");
        seeded_state(&state);
        let fetch = Canned::new(vec![
            ("https://huggingface.co/api/models/acme/gated", 200, SIB),
            ("https://huggingface.co/acme/gated/", 200, ""),
            ("https://huggingface.co/api/models/acme/off", 200, SIB),
            ("https://huggingface.co/acme/off/", 401, ""),
        ]);
        let hook = dir.join("hook.sh");
        fs::write(&hook, "#!/bin/sh\ncat > /dev/null\nexit 0\n").unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let opened = dir.join("opened.json");
        let args = probe_args(&state, Some(&opened), Some(&hook));
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = recheck_closed_with(&fetch, Some("tok"), None, &args, &mut out, &mut err);
        let text = String::from_utf8(out).unwrap();
        assert_eq!(code, 0, "{}", String::from_utf8_lossy(&err));
        assert!(
            text.contains("scanned this run: 1, scan failures: 0"),
            "{text}"
        );
        assert!(text.contains("  opened: acme/gated"), "{text}");
        let list = fs::read_to_string(&opened).unwrap();
        assert!(list.contains("\"repo\": \"acme/gated\""), "{list}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_stix_with_and_without_check() {
        assert_eq!(
            parse(&argv(&["stix"])).unwrap(),
            Command::Stix {
                root: PathBuf::from("."),
                check: false
            }
        );
        assert_eq!(
            parse(&argv(&["stix", "--check"])).unwrap(),
            Command::Stix {
                root: PathBuf::from("."),
                check: true
            }
        );
        assert!(parse(&argv(&["validate", "--check"])).is_err());
        assert_eq!(
            parse(&argv(&["validate", "--changed-since", "HEAD~1"])).unwrap(),
            Command::Validate {
                root: PathBuf::from("."),
                changed_since: Some("HEAD~1".into())
            }
        );
        assert!(parse(&argv(&["build", "--changed-since", "HEAD~1"])).is_err());
        assert!(parse(&argv(&["validate", "--changed-since"])).is_err());
    }

    #[test]
    fn stix_writes_a_bundle_with_the_indicator_record_and_check_passes_after() {
        let dir = scratch_archive("stix-write");
        fs::create_dir_all(dir.join("records/2026-11")).unwrap();
        fs::write(
            dir.join("records/2026-11/2026-11-27-example.md"),
            crate::record::tests::GOOD,
        )
        .unwrap();
        let root = dir.to_string_lossy().into_owned();
        let (code, out, err) = run_capture(&["stix", "--root", &root]);
        assert_eq!(code, 0, "{err}");
        assert!(out.contains("Wrote 1 file(s)"));
        let bundle: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(dir.join("dist/stix.json")).unwrap()).unwrap();
        let indicators = bundle["objects"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o["type"] == "indicator")
            .count();
        assert_eq!(indicators, 1);
        let (code, out, _) = run_capture(&["stix", "--root", &root, "--check"]);
        assert_eq!(code, 0);
        assert!(out.contains("matches the records"));
        fs::write(dir.join("dist/stix.json"), "stale").unwrap();
        let (code, _, err) = run_capture(&["stix", "--root", &root, "--check"]);
        assert_eq!(code, 1);
        assert!(err.contains("out of date"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn stix_refuses_a_broken_archive_and_writes_nothing() {
        let dir = scratch_archive("stix-broken");
        fs::create_dir_all(dir.join("records/2026-11")).unwrap();
        fs::write(dir.join("records/2026-11/bad.md"), "not a record").unwrap();
        let root = dir.to_string_lossy().into_owned();
        let (code, _, err) = run_capture(&["stix", "--root", &root]);
        assert_eq!(code, 1);
        assert!(err.contains("problems found"));
        assert!(!dir.join("dist/stix.json").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn build_reports_a_missing_readme() {
        let dir = std::env::temp_dir().join("mti-cli-no-readme");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("taxonomy")).unwrap();
        fs::create_dir_all(dir.join("records")).unwrap();
        fs::copy(
            concat!(env!("CARGO_MANIFEST_DIR"), "/taxonomy/categories.toml"),
            dir.join(TAXONOMY_PATH),
        )
        .unwrap();
        let root = dir.to_string_lossy().into_owned();
        let (code, _, err) = run_capture(&["build", "--root", &root]);
        assert_eq!(code, 1);
        assert!(err.contains("cannot read"));
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(test)]
mod limit_tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn recheck_reads_a_limit_and_refuses_a_bad_one() {
        assert_eq!(
            parse(&args(&["recheck", "--limit", "5"])).unwrap(),
            Command::Recheck {
                root: PathBuf::from("."),
                limit: Some(5)
            }
        );
        assert_eq!(
            parse(&args(&["recheck"])).unwrap(),
            Command::Recheck {
                root: PathBuf::from("."),
                limit: None
            }
        );
        assert!(parse(&args(&["recheck", "--limit"]))
            .unwrap_err()
            .contains("--limit needs a number"));
        assert!(parse(&args(&["recheck", "--limit", "many"]))
            .unwrap_err()
            .contains("whole number, not 'many'"));
        assert!(parse(&args(&["recheck", "--limit", "0"]))
            .unwrap_err()
            .contains("at least 1"));
        assert!(parse(&args(&["build", "--limit", "5"]))
            .unwrap_err()
            .contains("unknown option '--limit'"));
    }
}

#[cfg(test)]
mod clawhub_flag_tests {
    use super::*;

    fn words(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|p| p.to_string()).collect()
    }

    #[test]
    fn the_clawhub_slugs_flag_takes_a_file_and_refuses_a_missing_one() {
        assert_eq!(
            parse(&words(&["collect", "--clawhub-slugs", "slugs.json"])).unwrap(),
            Command::Collect {
                root: PathBuf::from("."),
                since: None,
                tickets: None,
                clawhub_slugs: Some(PathBuf::from("slugs.json")),
                held: None,
                private: None,
            }
        );
        assert!(parse(&words(&["collect", "--held"]))
            .unwrap_err()
            .contains("--held needs a folder"));
        assert!(matches!(
            parse(&words(&["collect", "--held", "open"])).unwrap(),
            Command::Collect { held: Some(_), .. }
        ));
        assert!(parse(&words(&["collect", "--clawhub-slugs"]))
            .unwrap_err()
            .contains("--clawhub-slugs needs a file"));
    }
}
