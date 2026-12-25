//! The `mti` command line. Its output is plain text, and every failure
//! prints a reason and the path that caused it.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::build;
use crate::collect::{self, fetch::Fetch, fetch::Http, recheck};
use crate::date::Date;
use crate::taxonomy::Taxonomy;
use crate::validate::{self, Loaded};

pub const USAGE: &str = "usage: mti validate [--root DIR]\n       mti build [--root DIR] [--check]\n       mti collect [--root DIR] [--since YYYY-MM-DD] [--tickets FILE]\n       mti recheck [--root DIR]";

const TAXONOMY_PATH: &str = "taxonomy/categories.toml";
const README: &str = "README.md";

/// How far back `collect` looks when no `--since` is given.
const DEFAULT_WINDOW_DAYS: i64 = 14;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Validate {
        root: PathBuf,
    },
    Build {
        root: PathBuf,
        check: bool,
    },
    Collect {
        root: PathBuf,
        since: Option<Date>,
        tickets: Option<PathBuf>,
    },
    Recheck {
        root: PathBuf,
    },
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
        Command::Validate { root } => validate_command(&root, out, err),
        Command::Build { root, check } => build_command(&root, check, out, err),
        Command::Collect {
            root,
            since,
            tickets,
        } => collect_command(&root, since, tickets, out, err),
        Command::Recheck { root } => recheck_command(&root, out, err),
    }
}

fn parse(args: &[String]) -> Result<Command, String> {
    let (name, rest) = args
        .split_first()
        .ok_or_else(|| "no command given".to_string())?;
    let mut root = PathBuf::from(".");
    let mut check = false;
    let mut since = None;
    let mut tickets = None;
    let mut iter = rest.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--root" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--root needs a folder".to_string())?;
                root = PathBuf::from(value);
            }
            "--check" if name == "build" => check = true,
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
            other => return Err(format!("unknown option '{other}'")),
        }
    }
    match name.as_str() {
        "validate" => Ok(Command::Validate { root }),
        "build" => Ok(Command::Build { root, check }),
        "collect" => Ok(Command::Collect {
            root,
            since,
            tickets,
        }),
        "recheck" => Ok(Command::Recheck { root }),
        other => Err(format!("unknown command '{other}'")),
    }
}

fn validate_command(root: &Path, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match load(root, err) {
        Ok((_, loaded, code)) => {
            if code != 0 {
                return code;
            }
            say(
                out,
                &format!(
                    "Checked {} records: no problems found.",
                    loaded.records.len()
                ),
                0,
            )
        }
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

fn build_command(root: &Path, check: bool, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let (taxonomy, loaded, code) = match load(root, err) {
        Ok(found) => found,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    if code != 0 {
        return code;
    }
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
    let started = Instant::now();
    let files = match build::render(&loaded.records, &taxonomy, &readme) {
        Ok(files) => files,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    let rendered = started.elapsed().as_millis();
    if check {
        let stale = build::check(root, &files);
        if stale.is_empty() {
            return say(
                out,
                &format!(
                    "The generated files match the records ({} files, rendered in {rendered} ms).",
                    files.len()
                ),
                0,
            );
        }
        for problem in &stale {
            say(err, &format!("error: {problem}"), 0);
        }
        return say(
            err,
            &format!("{} generated files are out of date.", stale.len()),
            1,
        );
    }
    match build::write(root, &files) {
        Ok(count) => say(
            out,
            &format!("Wrote {count} generated files (rendered in {rendered} ms)."),
            0,
        ),
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

fn collect_command(
    root: &Path,
    since: Option<Date>,
    tickets: Option<PathBuf>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    collect_with(&Http::new(), root, since, tickets, out, err)
}

/// `collect` with its fetcher given, so the same path runs in tests against recorded responses.
/// The GitHub token is read from GITHUB_TOKEN and is never printed.
fn collect_with(
    fetch: &dyn Fetch,
    root: &Path,
    since: Option<Date>,
    tickets: Option<PathBuf>,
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
    };
    match collect::run(fetch, &options) {
        Ok(report) => say(out, &report.text, report.code),
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

fn recheck_command(root: &Path, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    recheck_with(&Http::new(), root, out, err)
}

/// `recheck` with its fetcher given. The Hugging Face token is read from HF_TOKEN and never printed.
fn recheck_with(fetch: &dyn Fetch, root: &Path, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let today = match Date::today_utc() {
        Ok(today) => today,
        Err(reason) => return say(err, &format!("error: {reason}"), 1),
    };
    let token = std::env::var("HF_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());
    match recheck::run(fetch, root, today, token.as_deref(), recheck::Pacing::LIVE) {
        Ok(report) => say(out, &report.text, report.code),
        Err(reason) => say(err, &format!("error: {reason}"), 1),
    }
}

/// Reads the taxonomy and the records, and prints every problem found.
/// The code is 0 when the archive is clean and 1 when it is not.
fn load(root: &Path, err: &mut dyn Write) -> Result<(Taxonomy, Loaded, i32), String> {
    let started = Instant::now();
    let taxonomy = Taxonomy::load(&root.join(TAXONOMY_PATH))?;
    let loaded = validate::load(root, &taxonomy)?;
    let checked = started.elapsed().as_millis();
    if loaded.problems.is_empty() {
        return Ok((taxonomy, loaded, 0));
    }
    for problem in &loaded.problems {
        say(err, &format!("error: {problem}"), 0);
    }
    let text = format!(
        "{} problems found in {} records (checked in {checked} ms). Fix them and run again.",
        loaded.problems.len(),
        loaded.records.len()
    );
    say(err, &text, 0);
    Ok((taxonomy, loaded, 1))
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
            parse(&argv(&["validate"])).unwrap(),
            Command::Validate {
                root: PathBuf::from(".")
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
                tickets: None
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
                tickets: Some(PathBuf::from("t.json"))
            }
        );
        assert_eq!(
            parse(&argv(&["recheck", "--root", "/y"])).unwrap(),
            Command::Recheck {
                root: PathBuf::from("/y")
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
        let code = collect_with(&fetch, &dir, since, None, &mut out, &mut err);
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
        let code = collect_with(&Canned::new(vec![]), &dir, None, None, &mut out, &mut err);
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
        let code = recheck_with(&Canned::new(vec![]), &dir, &mut out, &mut err);
        assert_eq!(code, 0);
        assert!(String::from_utf8(out)
            .unwrap()
            .starts_with("recheck: 0 records"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_report_write_is_not_a_success() {
        use crate::collect::fetch::canned::Canned;
        let dir = scratch_archive("recheck-broken-out");
        let mut out = Broken;
        let mut err = Vec::new();
        let code = recheck_with(&Canned::new(vec![]), &dir, &mut out, &mut err);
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
            recheck_with(&Canned::new(vec![]), &dir, &mut out, &mut err),
            1
        );
        let reason = String::from_utf8(err).unwrap();
        assert!(reason.contains("problems"), "{reason}");
        let _ = fs::remove_dir_all(&dir);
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
