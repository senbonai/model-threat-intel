//! The OpenSSF malicious package reports: OSV records with MAL- ids, kept in
//! the repository under `osv/malicious/{ecosystem}/{package}/`. The npm folder
//! holds more entries than one git tree can list, so the reports are found
//! through the commits made under each ecosystem folder since the window
//! opened, which are paged and capped. Only the reports of packages whose name
//! passes the agent gate are read, all as they stood at the newest of those
//! commits. A report that lists the versions of its package becomes a malicious
//! tool record in the MT-TOOL-MALICIOUS category; any other report stays a lead.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use std::thread;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};

use super::candidate::{tool_candidate, NamedTool};
use super::fetch::{expect_ok, Fetch, Reply};
use super::osv::schema_drift;
use super::source::{self, passes_agent_gate, run_source, Contract, Drift, Outcome, Unit};
use super::{Skips, SourceRun};
use crate::date::Date;

const REPO: &str = "https://api.github.com/repos/ossf/malicious-packages";
const RAW: &str = "https://raw.githubusercontent.com/ossf/malicious-packages";
/// The most gated packages one run reads in an ecosystem.
pub const MAX_GATED_PACKAGES: usize = 200;
/// The most commits one run reads in an ecosystem.
pub const MAX_COMMITS: usize = 1000;
/// The most pages of changed files read for one commit. GitHub lists at most
/// 3,000 files of a commit, so a full last page means some may be missing.
pub const MAX_FILE_PAGES: usize = 10;
const COMMITS_PER_PAGE: usize = 100;
const FILES_PER_PAGE: usize = 300;

const CONTRACT: Contract = Contract {
    shape: "commits under osv/malicious/{npm,pypi} with OSV reports of schema 1.x",
};

/// The ecosystem folders read, under `osv/malicious`, spelled as the repository does.
pub const ECOSYSTEMS: [&str; 2] = ["npm", "pypi"];

#[derive(Debug, Deserialize)]
struct Folder {
    name: String,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Debug, Deserialize)]
struct CommitRef {
    sha: String,
}

#[derive(Debug, Deserialize)]
struct Commit {
    files: Vec<Changed>,
}

/// One file a commit changed.
#[derive(Debug, Deserialize)]
struct Changed {
    filename: String,
    status: String,
    previous_filename: Option<String>,
}

/// One report as read: the ecosystem, the package folder and the OSV record.
#[derive(Debug, Deserialize)]
pub struct Report {
    ecosystem: String,
    package: String,
    record: Record,
}

#[derive(Debug, Deserialize)]
pub struct Record {
    id: String,
    summary: Option<String>,
    published: Option<String>,
    schema_version: Option<String>,
    #[serde(default)]
    affected: Vec<Affected>,
}

/// One affected entry of an OSV record: the package and the versions it lists.
#[derive(Debug, Deserialize)]
pub struct Affected {
    package: Option<AffectedPackage>,
    #[serde(default)]
    versions: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AffectedPackage {
    name: String,
}

/// The versions a report lists for its package, joined for the record, or `None`
/// when the report lists none. A range alone is not a version, so it is not used.
fn listed_versions(record: &Record, package: &str) -> Option<String> {
    let versions: Vec<&str> = record
        .affected
        .iter()
        .filter(|entry| entry.package.as_ref().is_some_and(|p| p.name == package))
        .flat_map(|entry| entry.versions.iter().map(String::as_str))
        .collect();
    if versions.is_empty() {
        None
    } else {
        Some(versions.join(", "))
    }
}

/// The OpenSSF adapter. `pause` is the wait between requests, so the reads stay
/// polite. `token` is sent to the API only, never to the raw file host.
pub struct Ossf<'a> {
    pause: Duration,
    token: Option<&'a str>,
    since: Date,
    /// Commits already read, so one that touched both ecosystems is asked for once.
    commits: RefCell<HashMap<String, Rc<Vec<Changed>>>>,
}

/// Reads every ecosystem. A failing ecosystem is recorded and the others still run.
pub fn collect(fetch: &dyn Fetch, token: Option<&str>, pause: Duration, since: Date) -> SourceRun {
    run_source(&Ossf::new(token, pause, since), fetch, since)
}

impl<'a> Ossf<'a> {
    fn new(token: Option<&'a str>, pause: Duration, since: Date) -> Ossf<'a> {
        Ossf {
            pause,
            token,
            since,
            commits: RefCell::new(HashMap::new()),
        }
    }

    fn get(&self, web: &dyn Fetch, url: &str) -> Result<String, String> {
        if !self.pause.is_zero() {
            thread::sleep(self.pause);
        }
        let mut headers = vec![("Accept", "application/vnd.github+json".to_string())];
        if let Some(token) = self.token.filter(|_| url.starts_with(REPO)) {
            headers.push(("Authorization", format!("Bearer {token}")));
        }
        web.get(url, &headers)
            .and_then(|reply| expect_ok(url, reply))
    }

    fn read<T: DeserializeOwned>(
        &self,
        web: &dyn Fetch,
        url: &str,
        what: &str,
    ) -> Result<T, String> {
        let body = self.get(web, url)?;
        serde_json::from_str(&body)
            .map_err(|e| format!("{url}: the {what} is not in the expected form ({e})"))
    }

    /// A commit list for a folder that isn't there is empty rather than an
    /// error, so the folder is looked for first.
    fn check_folder(&self, web: &dyn Fetch, ecosystem: &str) -> Result<(), String> {
        let url = format!("{REPO}/contents/osv/malicious");
        let folders: Vec<Folder> = self.read(web, &url, "folder list")?;
        if folders
            .iter()
            .any(|f| f.name == ecosystem && f.kind == "dir")
        {
            Ok(())
        } else {
            Err(format!("no {ecosystem} folder in the repository"))
        }
    }

    /// The commits under an ecosystem folder since the window opened, newest first.
    fn commit_list(&self, web: &dyn Fetch, ecosystem: &str) -> Result<Vec<String>, String> {
        let mut seen = HashSet::new();
        let mut shas = Vec::new();
        // One page more than the commit cap needs, so a list that never ends is
        // refused too.
        let pages = MAX_COMMITS / COMMITS_PER_PAGE + 1;
        let mut ended = false;
        for page in 1..=pages {
            let url = format!(
                "{REPO}/commits?path=osv/malicious/{ecosystem}&since={}T00:00:00Z&per_page={COMMITS_PER_PAGE}&page={page}",
                self.since
            );
            let list: Vec<CommitRef> = self.read(web, &url, "commit list")?;
            let last = list.len() < COMMITS_PER_PAGE;
            // A commit made while the list is paged pushes older ones down a
            // page, so the same one can come back twice.
            shas.extend(
                list.into_iter()
                    .map(|c| c.sha)
                    .filter(|sha| seen.insert(sha.clone())),
            );
            if last {
                ended = true;
                break;
            }
        }
        if !ended || shas.len() > MAX_COMMITS {
            return Err(format!(
                "more than {MAX_COMMITS} commits under osv/malicious/{ecosystem} since {}, so the window is too wide to read",
                self.since
            ));
        }
        Ok(shas)
    }

    fn changed(&self, web: &dyn Fetch, sha: &str) -> Result<Rc<Vec<Changed>>, String> {
        if let Some(files) = self.commits.borrow().get(sha) {
            return Ok(Rc::clone(files));
        }
        let mut files = Vec::new();
        let mut whole = false;
        for page in 1..=MAX_FILE_PAGES {
            let url = format!("{REPO}/commits/{sha}?per_page={FILES_PER_PAGE}&page={page}");
            let commit: Commit = self.read(web, &url, "commit")?;
            let count = commit.files.len();
            files.extend(commit.files);
            if count < FILES_PER_PAGE {
                whole = true;
                break;
            }
        }
        if !whole {
            return Err(format!(
                "commit {sha} changes more files than the {} that can be listed",
                MAX_FILE_PAGES * FILES_PER_PAGE
            ));
        }
        let files = Rc::new(files);
        self.commits
            .borrow_mut()
            .insert(sha.to_string(), Rc::clone(&files));
        Ok(files)
    }

    /// The report files the commits added or changed and that are still there
    /// after the newest one, as paths under the repository root.
    fn report_paths(
        &self,
        web: &dyn Fetch,
        ecosystem: &str,
        shas: &[String],
    ) -> Result<BTreeSet<String>, String> {
        let prefix = format!("osv/malicious/{ecosystem}/");
        let mut paths = BTreeSet::new();
        for sha in shas.iter().rev() {
            for file in self.changed(web, sha)?.iter() {
                if file.status == "removed" {
                    paths.remove(&file.filename);
                    continue;
                }
                if file.status == "renamed" {
                    if let Some(old) = &file.previous_filename {
                        paths.remove(old);
                    }
                }
                let report = file.filename.starts_with(&prefix)
                    && file.filename.rsplit_once('/').is_some_and(|(_, name)| {
                        name.starts_with("MAL-") && name.ends_with(".json")
                    });
                if report {
                    paths.insert(file.filename.clone());
                }
            }
        }
        Ok(paths)
    }

    /// The gated reports of one ecosystem changed since the window opened.
    fn reports(&self, web: &dyn Fetch, ecosystem: &str) -> Result<Vec<Value>, String> {
        self.check_folder(web, ecosystem)?;
        let shas = self.commit_list(web, ecosystem)?;
        let Some(newest) = shas.first() else {
            return Ok(Vec::new());
        };
        let prefix = format!("osv/malicious/{ecosystem}/");
        // A scoped package sits one folder deeper, at `@scope/name`, so the
        // package is everything between the ecosystem and the file name.
        let mut gated: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for path in self.report_paths(web, ecosystem, &shas)? {
            let package = path
                .strip_prefix(&prefix)
                .and_then(|rest| rest.rsplit_once('/'))
                .map(|(package, _)| package.to_string());
            if let Some(package) = package.filter(|p| passes_agent_gate(p)) {
                gated.entry(package).or_default().push(path);
            }
        }
        if gated.len() > MAX_GATED_PACKAGES {
            return Err(format!(
                "{} gated packages is more than the {MAX_GATED_PACKAGES} one run reads",
                gated.len()
            ));
        }
        let mut out = Vec::new();
        for (package, paths) in gated {
            for path in paths {
                let url = format!("{RAW}/{newest}/{path}");
                let body = self.get(web, &url)?;
                let record: Value = serde_json::from_str(&body)
                    .map_err(|e| format!("{url}: the report is not JSON ({e})"))?;
                out.push(json!({ "ecosystem": ecosystem, "package": package, "record": record }));
            }
        }
        Ok(out)
    }
}

impl source::Source for Ossf<'_> {
    type Raw = Value;
    type Typed = Report;
    type Key = &'static str;

    fn id(&self) -> &'static str {
        "ossf-malicious"
    }

    fn name(&self) -> &'static str {
        "OpenSSF malicious packages"
    }

    fn contract(&self) -> &Contract {
        &CONTRACT
    }

    fn units(&self) -> Vec<Unit<&'static str>> {
        ECOSYSTEMS
            .iter()
            .map(|&ecosystem| Unit {
                key: ecosystem,
                label: format!("{ecosystem} malicious packages"),
                url: format!("{REPO}/commits"),
                headers: Vec::new(),
                post: None,
            })
            .collect()
    }

    /// The gated reports, read as one JSON list.
    fn pull(&self, web: &dyn Fetch, unit: &Unit<&'static str>) -> Result<Reply, String> {
        let reports = self.reports(web, unit.key)?;
        Ok(Reply {
            status: 200,
            body: Value::Array(reports).to_string(),
            link: None,
        })
    }

    fn split(&self, _unit: &Unit<&'static str>, body: &str) -> Result<Vec<Value>, Drift> {
        let list: Vec<Value> = serde_json::from_str(body).map_err(|e| {
            Drift::new(
                &e,
                format!("the report list is not in the expected form ({e})"),
            )
        })?;
        Ok(list)
    }

    fn parse(&self, raw: &Value) -> Result<Report, Drift> {
        let report: Report = serde_json::from_value(raw.clone()).map_err(|e| Drift::item(&e))?;
        match schema_drift(report.record.schema_version.as_deref(), "a report") {
            Some(drift) => Err(drift),
            None => Ok(report),
        }
    }

    fn normalise(&self, item: &Report, since: Date) -> Result<Outcome, &'static str> {
        let published = item
            .record
            .published
            .as_deref()
            .and_then(|t| Date::parse(t.get(..10)?).ok())
            .ok_or(Skips::NO_DATE)?;
        if published < since {
            return Err(Skips::OLDER);
        }
        let about_agents = passes_agent_gate(&item.package)
            || passes_agent_gate(item.record.summary.as_deref().unwrap_or(""));
        if !about_agents {
            return Err(Skips::NOT_AGENT_RELATED);
        }
        // A report is about a package that was malicious from the start, so a
        // report that lists its versions is a malicious tool record.
        if let Some(versions) = listed_versions(&item.record, &item.package) {
            let url = format!("https://osv.dev/vulnerability/{}", item.record.id);
            let title = item
                .record
                .summary
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| {
                    format!("Malicious {} package {}", item.ecosystem, item.package)
                });
            let tool = NamedTool {
                hub: item.ecosystem.to_ascii_lowercase(),
                package: item.package.clone(),
                version: versions,
            };
            return Ok(Outcome::candidate(tool_candidate(
                tool,
                &url,
                &title,
                published,
                "OpenSSF malicious-packages",
            )));
        }
        Ok(Outcome::Lead(format!(
            "{} malicious package report {} ({published}) names {}, no category yet: https://osv.dev/vulnerability/{}",
            item.ecosystem, item.record.id, item.package, item.record.id
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::super::fetch::canned::Canned;
    use super::*;

    const API: &str = "https://api.github.com/repos/ossf/malicious-packages";
    const FILES: &str = "https://raw.githubusercontent.com/ossf/malicious-packages";
    const FOLDERS: &str = r#"[{"name":"npm","type":"dir"},{"name":"pypi","type":"dir"},{"name":"README.md","type":"file"}]"#;
    const REPORT: &str = r#"{"id":"MAL-2026-1","summary":"Malicious MCP server","published":"2026-12-20T00:00:00Z","schema_version":"1.9.0"}"#;
    const MCP: &str = "osv/malicious/npm/mcp-evil-server/MAL-2026-1.json";

    fn since() -> Date {
        Date::parse("2000-01-01").unwrap()
    }

    fn folders() -> (String, String) {
        (format!("{API}/contents/osv/malicious"), FOLDERS.to_string())
    }

    fn list(ecosystem: &str, page: usize, shas: &[&str]) -> (String, String) {
        let body: Vec<Value> = shas.iter().map(|sha| json!({ "sha": sha })).collect();
        (
            format!("{API}/commits?path=osv/malicious/{ecosystem}&since=2000-01-01T00:00:00Z&per_page=100&page={page}"),
            Value::Array(body).to_string(),
        )
    }

    /// One page of a commit's files, as (status, filename).
    fn commit(sha: &str, page: usize, files: &[(&str, &str)]) -> (String, String) {
        let files: Vec<Value> = files
            .iter()
            .map(|(status, name)| json!({ "status": status, "filename": name }))
            .collect();
        (
            format!("{API}/commits/{sha}?per_page=300&page={page}"),
            json!({ "files": files }).to_string(),
        )
    }

    fn raw(sha: &str, path: &str, body: &str) -> (String, String) {
        (format!("{FILES}/{sha}/{path}"), body.to_string())
    }

    fn canned(routes: &[(String, String)]) -> Canned {
        Canned::new(
            routes
                .iter()
                .map(|(url, body)| (url.as_str(), 200, body.as_str()))
                .collect(),
        )
    }

    fn repo(report: &str) -> Canned {
        canned(&[
            folders(),
            list("npm", 1, &["c1"]),
            list("pypi", 1, &[]),
            commit(
                "c1",
                1,
                &[
                    ("added", "osv/malicious/npm/awan-baileys/MAL-2026-9.json"),
                    ("added", MCP),
                    ("added", "osv/malicious/npm/mcp-evil-server/README.md"),
                    ("added", "osv/malicious/npm/mcp-evil-server/OSV-1.json"),
                    ("added", "osv/malicious/pypi/mcp-other/MAL-2026-8.json"),
                ],
            ),
            raw("c1", MCP, report),
        ])
    }

    fn fixture() -> Canned {
        repo(REPORT)
    }

    fn run(fetch: &Canned) -> SourceRun {
        collect(fetch, None, Duration::ZERO, since())
    }

    fn requested(fetch: &Canned) -> Vec<String> {
        fetch
            .requests
            .borrow()
            .iter()
            .map(|r| r.0.clone())
            .collect()
    }

    fn adapter() -> Ossf<'static> {
        Ossf::new(None, Duration::ZERO, since())
    }

    fn unit(key: &'static str) -> Unit<&'static str> {
        Unit {
            key,
            label: key.into(),
            url: String::new(),
            headers: vec![],
            post: None,
        }
    }

    fn failed_with(run: &SourceRun, words: &str) {
        assert!(
            run.errors.iter().any(|e| e.contains(words)),
            "{words}: {:?}",
            run.errors
        );
    }

    #[test]
    fn only_the_reports_of_gated_packages_are_read_and_become_leads() {
        let fetch = fixture();
        let run = run(&fetch);
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert!(run.found.is_empty());
        assert_eq!(run.leads.len(), 1, "{:?}", run.leads);
        assert!(run.leads[0].starts_with(
            "npm malicious package report MAL-2026-1 (2026-12-20) names mcp-evil-server"
        ));
        assert!(run.leads[0].ends_with("https://osv.dev/vulnerability/MAL-2026-1"));
        let raw: Vec<String> = requested(&fetch)
            .into_iter()
            .filter(|u| u.starts_with(FILES))
            .collect();
        assert_eq!(raw, vec![format!("{FILES}/c1/{MCP}")]);
    }

    #[test]
    fn a_scoped_package_is_read_under_its_full_name() {
        let path = "osv/malicious/npm/@evil/mcp-server/MAL-2026-1.json";
        let fetch = canned(&[
            folders(),
            list("npm", 1, &["c1"]),
            list("pypi", 1, &[]),
            commit("c1", 1, &[("added", path)]),
            raw("c1", path, REPORT),
        ]);
        let run = run(&fetch);
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert!(run.leads[0].contains("names @evil/mcp-server,"));
    }

    #[test]
    fn commits_are_replayed_oldest_first_so_only_what_is_still_there_is_read() {
        let old = "osv/malicious/npm/mcp-a/OSV-1.json";
        let gone = "osv/malicious/npm/mcp-b/MAL-2026-2.json";
        let before = "osv/malicious/npm/mcp-c/MAL-2026-3.json";
        let after = "osv/malicious/npm/mcp-c/MAL-2026-4.json";
        let renamed = json!({ "files": [
            { "status": "renamed", "filename": MCP, "previous_filename": old },
            { "status": "renamed", "filename": after, "previous_filename": before },
            { "status": "removed", "filename": gone },
        ]});
        let fetch = canned(&[
            folders(),
            list("npm", 1, &["new", "old"]),
            list("pypi", 1, &[]),
            commit("old", 1, &[("added", gone), ("added", before)]),
            (
                format!("{API}/commits/new?per_page=300&page=1"),
                renamed.to_string(),
            ),
            raw("new", MCP, REPORT),
            raw("new", after, &REPORT.replace("MAL-2026-1", "MAL-2026-4")),
        ]);
        let run = run(&fetch);
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert_eq!(run.leads.len(), 2, "{:?}", run.leads);
        assert!(!requested(&fetch)
            .iter()
            .any(|u| u.contains("MAL-2026-2") || u.contains("MAL-2026-3")));
    }

    #[test]
    fn commit_and_file_lists_are_paged_and_a_shared_commit_is_read_once() {
        let first: Vec<String> = (0..100).map(|i| format!("s{i}")).collect();
        let first: Vec<&str> = first.iter().map(String::as_str).collect();
        let filler: Vec<String> = (0..300).map(|i| format!("docs/{i}")).collect();
        let filler: Vec<(&str, &str)> = filler.iter().map(|n| ("added", n.as_str())).collect();
        let mut routes = vec![
            folders(),
            list("npm", 1, &first),
            // The last commit of the first page comes back on the second.
            list("npm", 2, &["s99", "big"]),
            list("pypi", 1, &["big"]),
            commit("big", 1, &filler),
            commit("big", 2, &[("added", MCP)]),
            raw("s0", MCP, REPORT),
        ];
        routes.extend(first.iter().map(|sha| commit(sha, 1, &[])));
        let fetch = canned(&routes);
        let run = run(&fetch);
        assert!(run.errors.is_empty(), "{:?}", run.errors);
        assert_eq!(run.leads.len(), 1, "{:?}", run.leads);
        let asked = requested(&fetch);
        let count = |part: &str| asked.iter().filter(|u| u.contains(part)).count();
        assert_eq!(count("/commits/big?"), 2);
        assert_eq!(count("/commits/s99?"), 1);
    }

    #[test]
    fn too_many_commits_stops_the_read() {
        let mut routes = vec![folders(), list("pypi", 1, &[])];
        // Routes match by prefix, so page 11 has to come before page 1.
        for page in (1..=11).rev() {
            let shas: Vec<String> = (0..100).map(|i| format!("p{page}-{i}")).collect();
            let shas: Vec<&str> = shas.iter().map(String::as_str).collect();
            routes.push(list("npm", page, &shas));
        }
        let fetch = canned(&routes);
        failed_with(&run(&fetch), "more than 1000 commits");
        assert!(!requested(&fetch).iter().any(|u| u.contains("/commits/p")));
    }

    #[test]
    fn a_commit_list_that_keeps_repeating_is_refused() {
        let shas: Vec<String> = (0..100).map(|i| format!("s{i}")).collect();
        let shas: Vec<&str> = shas.iter().map(String::as_str).collect();
        let mut routes = vec![folders(), list("pypi", 1, &[])];
        // Page 1 is a prefix of pages 10 and 11, so they answer with it again.
        routes.extend((1..=9).map(|page| list("npm", page, &shas)));
        let fetch = canned(&routes);
        failed_with(&run(&fetch), "more than 1000 commits");
        let lists = requested(&fetch)
            .iter()
            .filter(|u| u.contains("path=osv/malicious/npm"))
            .count();
        assert_eq!(lists, 11);
    }

    #[test]
    fn a_commit_with_more_files_than_can_be_listed_stops_the_read() {
        let full: Vec<(&str, &str)> = vec![("added", "docs/a"); 300];
        let mut routes = vec![folders(), list("npm", 1, &["big"]), list("pypi", 1, &[])];
        routes.extend((1..=MAX_FILE_PAGES).map(|page| commit("big", page, &full)));
        failed_with(
            &run(&canned(&routes)),
            "commit big changes more files than the 3000",
        );
    }

    #[test]
    fn a_missing_folder_is_named_and_the_other_ecosystem_still_runs() {
        let fetch = canned(&[
            (
                format!("{API}/contents/osv/malicious"),
                r#"[{"name":"pypi","type":"dir"},{"name":"npm","type":"file"}]"#.to_string(),
            ),
            list("pypi", 1, &[]),
        ]);
        let run = run(&fetch);
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
        failed_with(&run, "no npm folder in the repository");
        assert!(requested(&fetch)
            .iter()
            .any(|u| u.contains("path=osv/malicious/pypi")));
    }

    #[test]
    fn a_failing_request_and_a_bad_reply_are_named() {
        let http = Canned::new(vec![("https://api.github.com/", 503, "down")]);
        failed_with(&run(&http), "HTTP 503");
        let shape = Canned::new(vec![("https://api.github.com/", 200, "{}")]);
        failed_with(&run(&shape), "the folder list is not in the expected form");
        let no_list = canned(&[folders()]);
        failed_with(&run(&no_list), "commits?path=");
        let no_files = canned(&[
            folders(),
            list("npm", 1, &["c1"]),
            (
                format!("{API}/commits/c1?per_page=300&page=1"),
                "{}".to_string(),
            ),
        ]);
        failed_with(&run(&no_files), "the commit is not in the expected form");
        let no_report = canned(&[
            folders(),
            list("npm", 1, &["c1"]),
            commit("c1", 1, &[("added", MCP)]),
        ]);
        failed_with(&run(&no_report), "mcp-evil-server/MAL-2026-1.json");
    }

    #[test]
    fn a_report_that_is_not_json_is_named() {
        failed_with(&run(&repo("not json")), "the report is not JSON");
    }

    #[test]
    fn too_many_gated_packages_stops_the_read() {
        let many: Vec<String> = (0..=MAX_GATED_PACKAGES)
            .map(|i| format!("osv/malicious/npm/mcp-{i}/MAL-2026-{i}.json"))
            .collect();
        let many: Vec<(&str, &str)> = many.iter().map(|n| ("added", n.as_str())).collect();
        let fetch = canned(&[
            folders(),
            list("npm", 1, &["c1"]),
            list("pypi", 1, &[]),
            commit("c1", 1, &many),
        ]);
        failed_with(&run(&fetch), "201 gated packages is more than the 200");
    }

    #[test]
    fn the_token_goes_to_the_api_and_never_to_the_file_host() {
        let fetch = fixture();
        collect(&fetch, Some("t0ken"), Duration::from_millis(1), since());
        for (url, headers) in fetch.requests.borrow().iter() {
            let sent = headers.iter().any(|h| h == "Authorization");
            assert_eq!(sent, url.starts_with(API), "{url}");
        }
    }

    #[test]
    fn a_report_on_any_minor_version_of_the_first_schema_is_read() {
        for version in ["1.7.5", "1.9.3"] {
            let other = REPORT.replace("1.9.0", version);
            let run = run(&repo(&other));
            assert!(run.quarantine.is_none(), "{version}: {:?}", run.errors);
            assert!(run.errors.is_empty(), "{version}: {:?}", run.errors);
        }
    }

    #[test]
    fn a_report_on_another_schema_is_drift_for_its_field() {
        let other = REPORT.replace("1.9.0", "2.0.0");
        let run = run(&repo(&other));
        let quarantine = run.quarantine.expect("quarantined");
        assert_eq!(quarantine.field, "schema_version");
        assert!(run.leads.is_empty());
    }

    #[test]
    fn a_report_without_a_date_or_an_agent_word_is_refused() {
        let undated = REPORT.replace(
            "\"published\":\"2026-12-20T00:00:00Z\"",
            "\"published\":null",
        );
        let undated_run = self::run(&repo(&undated));
        assert_eq!(undated_run.skips.counts.get(Skips::NO_DATE), Some(&1));
        let later = Date::parse("2027-01-01").unwrap();
        let ossf = adapter();
        let old: Report = serde_json::from_str(&format!(
            r#"{{"ecosystem":"npm","package":"mcp-x","record":{REPORT}}}"#
        ))
        .unwrap();
        assert_eq!(
            source::Source::normalise(&ossf, &old, later),
            Err(Skips::OLDER)
        );
        // Folders are opened only when their name passes the gate, so a refusal on the
        // summary is checked on the report itself.
        let plain = Report {
            ecosystem: "npm".into(),
            package: "tidy-fmt".into(),
            record: Record {
                id: "MAL-2026-2".into(),
                summary: Some("Tidy formatter".into()),
                published: Some("2026-12-20T00:00:00Z".into()),
                schema_version: None,
                affected: Vec::new(),
            },
        };
        let ossf = adapter();
        assert_eq!(
            source::Source::normalise(&ossf, &plain, since()),
            Err(Skips::NOT_AGENT_RELATED)
        );
    }

    fn report_with(affected: &str) -> Report {
        let json = format!(
            r#"{{"ecosystem":"npm","package":"mcp-evil","record":{{"id":"MAL-2026-1","summary":"Malicious MCP server","published":"2026-12-20T00:00:00Z","schema_version":"1.9.0","affected":{affected}}}}}"#
        );
        serde_json::from_str(&json).unwrap()
    }

    #[test]
    fn a_report_that_lists_the_package_versions_becomes_a_tool_record() {
        use super::super::source::Source;
        let report = report_with(
            r#"[{"package":{"name":"mcp-evil","ecosystem":"npm"},"versions":["1.0.0","1.0.1"]},{"package":{"name":"other","ecosystem":"npm"},"versions":["9.9.9"]}]"#,
        );
        let outcome = adapter().normalise(&report, since());
        match outcome {
            Ok(Outcome::Candidate(c)) => {
                assert_eq!(c.kind, "malicious-skill");
                assert_eq!(c.subjects[0].hub, "npm");
                assert_eq!(c.subjects[0].repo, "mcp-evil");
                assert_eq!(c.affected[0].versions, "1.0.0, 1.0.1");
                assert_eq!(c.url, "https://osv.dev/vulnerability/MAL-2026-1");
                assert_eq!(c.sources[0].publisher, "OpenSSF malicious-packages");
                assert_eq!(c.title, "Malicious MCP server");
            }
            other => panic!("expected a candidate, got {other:?}"),
        }
    }

    #[test]
    fn a_report_without_a_summary_is_titled_from_its_ecosystem_and_package() {
        use super::super::source::Source;
        let mut report = report_with(
            r#"[{"package":{"name":"mcp-evil","ecosystem":"npm"},"versions":["1.0.0"]}]"#,
        );
        report.record.summary = Some("  ".into());
        let ossf = adapter();
        match ossf.normalise(&report, since()) {
            Ok(Outcome::Candidate(c)) => assert_eq!(c.title, "Malicious npm package mcp-evil"),
            other => panic!("expected a candidate, got {other:?}"),
        }
    }

    #[test]
    fn a_report_that_lists_no_version_for_its_package_stays_a_lead() {
        use super::super::source::Source;
        for affected in [
            "[]",
            r#"[{"package":{"name":"mcp-evil","ecosystem":"npm"},"ranges":[]}]"#,
            r#"[{"package":{"name":"other","ecosystem":"npm"},"versions":["1.0.0"]}]"#,
            r#"[{"versions":["1.0.0"]}]"#,
        ] {
            let report = report_with(affected);
            let outcome = adapter().normalise(&report, since());
            assert!(matches!(outcome, Ok(Outcome::Lead(_))), "{affected}");
        }
    }

    #[test]
    fn units_are_the_two_ecosystems_and_the_report_is_read_per_unit() {
        let ossf = adapter();
        let names: Vec<&str> = source::Source::units(&ossf).iter().map(|u| u.key).collect();
        assert_eq!(names, vec!["npm", "pypi"]);
        let pulled = source::Source::pull(&ossf, &fixture(), &unit("pypi")).unwrap();
        assert_eq!(pulled.body, "[]");
        let report = source::Source::split(&ossf, &unit("npm"), "[]").unwrap();
        assert!(report.is_empty());
        assert!(source::Source::split(&ossf, &unit("npm"), "{}")
            .unwrap_err()
            .reason
            .contains("not in the expected form"));
    }
}
