//! End to end tests: the real binary, run against small archives built in a
//! temporary folder, and against this repository itself.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const GOOD: &str = "+++\nschema_version = 5\nid = \"2026-11-27-example\"\nkind = \"malicious-model\"\ntitle = \"Code execution proof of concept: owner/name\"\npublic_line = \"Proof of concept, said to run code when the file is loaded.\"\ndate = 2026-11-27\ndate_precision = \"day\"\ndisclosed = 2026-11-27\nmodified_at = 2026-11-27T00:00:00Z\ncategory = [\"MT-EXEC-DESERIALISE\"]\nlayer = \"file\"\nseverity = \"critical\"\nconfidence = \"B\"\nreal_harm = \"none-known\"\npoc = true\nstatus = \"unknown\"\nstatus_checked = 2026-11-27\ndisputed = false\nfound_by = \"Example Labs\"\nsource_type = \"researcher-report\"\nmodel_name = \"name\"\nformat = []\nverdict = \"proof-of-concept\"\nfinding_count = 1\naffected_who = \"Anyone who loads or runs files from owner/name.\"\nfixed_by = \"\"\nscore = \"\"\ncwe = []\n\n[[subjects]]\nhub = \"huggingface\"\nrepo = \"owner/name\"\n\n[[sources]]\nurl = \"https://example.org/report\"\npublisher = \"Example Labs\"\npublished = 2026-11-27\nprimary = true\n+++\n\n## Sources\n\n- Example Labs, 2026-11-27: https://example.org/report\n";

const README: &str = "# Archive\n\n<!-- BEGIN:generated -->\nold\n<!-- END:generated -->\n";

fn real_taxonomy() -> String {
    fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/taxonomy/categories.toml"
    ))
    .unwrap()
}

/// A fresh folder with a taxonomy, a README with markers, and the given records.
fn archive(name: &str, records: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mti-it-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("taxonomy")).unwrap();
    fs::write(dir.join("taxonomy/categories.toml"), real_taxonomy()).unwrap();
    fs::write(dir.join("README.md"), README).unwrap();
    for (path, text) in records {
        let file = dir.join("records").join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    dir
}

fn mti(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mti"))
        .args(args)
        .output()
        .expect("the mti binary runs")
}

fn code(output: &Output) -> i32 {
    output.status.code().unwrap_or(-1)
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn root_arg(dir: &Path) -> String {
    dir.to_string_lossy().into_owned()
}

#[test]
fn a_clean_archive_validates_and_builds_and_checks() {
    let dir = archive("clean", &[("2026-11/2026-11-27-example.md", GOOD)]);
    let root = root_arg(&dir);
    let validated = mti(&["validate", "--root", &root]);
    assert_eq!(code(&validated), 0, "{}", stderr(&validated));
    assert!(stdout(&validated).contains("Checked 1 records"));
    let built = mti(&["build", "--root", &root]);
    assert_eq!(code(&built), 0, "{}", stderr(&built));
    assert!(stdout(&built).contains("and removed 0 stale ones"));
    let checked = mti(&["build", "--root", &root, "--check"]);
    assert_eq!(code(&checked), 0, "{}", stderr(&checked));
    assert!(stdout(&checked).contains("match the records"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_invalid_record_fails_validation_and_names_its_file() {
    let bad = GOOD.replace("real_harm = \"none-known\"", "real_harm = \"confirmed\"");
    let dir = archive("bad", &[("2026-11/2026-11-27-example.md", &bad)]);
    let root = root_arg(&dir);
    let output = mti(&["validate", "--root", &root]);
    assert_eq!(code(&output), 1);
    let text = stderr(&output);
    assert!(text.contains("2026-11-27-example.md"), "{text}");
    assert!(text.contains("confirmed harm"), "{text}");
    assert!(text.contains("problems found"), "{text}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn build_refuses_an_invalid_archive_and_writes_nothing() {
    let bad = GOOD.replace("real_harm = \"none-known\"", "real_harm = \"confirmed\"");
    let dir = archive("refuse", &[("2026-11/2026-11-27-example.md", &bad)]);
    let root = root_arg(&dir);
    let output = mti(&["build", "--root", &root]);
    assert_eq!(code(&output), 1);
    assert!(!dir.join("dist").exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_reports_a_generated_file_that_was_edited() {
    let dir = archive("stale", &[("2026-11/2026-11-27-example.md", GOOD)]);
    let root = root_arg(&dir);
    assert_eq!(code(&mti(&["build", "--root", &root])), 0);
    fs::write(dir.join("dist/stats.json"), "{}\n").unwrap();
    let output = mti(&["build", "--root", &root, "--check"]);
    assert_eq!(code(&output), 1);
    let text = stderr(&output);
    assert!(
        text.contains("stats.json") && text.contains("out of date"),
        "{text}"
    );
    assert!(text.contains("1 generated files are out of date"), "{text}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn check_reports_missing_generated_files() {
    let dir = archive("missing", &[("2026-11/2026-11-27-example.md", GOOD)]);
    let root = root_arg(&dir);
    let output = mti(&["build", "--root", &root, "--check"]);
    assert_eq!(code(&output), 1);
    assert!(stderr(&output).contains("is missing"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_readme_without_markers_stops_the_build() {
    let dir = archive("readme", &[("2026-11/2026-11-27-example.md", GOOD)]);
    fs::write(dir.join("README.md"), "no markers here\n").unwrap();
    let root = root_arg(&dir);
    let output = mti(&["build", "--root", &root]);
    assert_eq!(code(&output), 1);
    assert!(stderr(&output).contains("BEGIN:generated"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_missing_readme_stops_the_build() {
    let dir = archive("noreadme", &[("2026-11/2026-11-27-example.md", GOOD)]);
    fs::remove_file(dir.join("README.md")).unwrap();
    let root = root_arg(&dir);
    let output = mti(&["build", "--root", &root]);
    assert_eq!(code(&output), 1);
    assert!(stderr(&output).contains("cannot read"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_missing_taxonomy_stops_every_command() {
    let dir = archive("notaxonomy", &[]);
    fs::remove_file(dir.join("taxonomy/categories.toml")).unwrap();
    let root = root_arg(&dir);
    for args in [
        vec!["validate", "--root", &root],
        vec!["build", "--root", &root],
    ] {
        let output = mti(&args);
        assert_eq!(code(&output), 1);
        assert!(stderr(&output).contains("cannot read the category file"));
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_unknown_command_is_a_usage_error() {
    let output = mti(&["launch"]);
    assert_eq!(code(&output), 2);
    assert!(stderr(&output).contains("usage:"));
}

#[test]
fn the_shipped_archive_is_valid_and_its_outputs_are_current() {
    let root = env!("CARGO_MANIFEST_DIR");
    let validated = mti(&["validate", "--root", root]);
    assert_eq!(code(&validated), 0, "{}", stderr(&validated));
    let checked = mti(&["build", "--root", root, "--check"]);
    assert_eq!(code(&checked), 0, "{}", stderr(&checked));
    let stix = mti(&["stix", "--root", root, "--check"]);
    assert_eq!(code(&stix), 0, "{}", stderr(&stix));
}

/// The bytes of every file in `dist/` (at any depth) and the README, keyed by path, as the build leaves them.
fn generated(dir: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    collect_files(dir, &dir.join("dist"), &mut files);
    files.insert("README.md".into(), fs::read(dir.join("README.md")).unwrap());
    files
}

fn collect_files(root: &Path, dir: &Path, files: &mut std::collections::BTreeMap<String, Vec<u8>>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_files(root, &path, files);
        } else {
            let key = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            files.insert(key, fs::read(&path).unwrap());
        }
    }
}

#[test]
fn two_builds_of_the_same_records_are_byte_identical() {
    let dir = archive("twice", &[("2026-11/2026-11-27-example.md", GOOD)]);
    let root = root_arg(&dir);
    let first_build = mti(&["build", "--root", &root]);
    assert_eq!(code(&first_build), 0, "{}", stderr(&first_build));
    let first = generated(&dir);
    assert!(first.contains_key("dist/feed-recent.json"));
    let second_build = mti(&["build", "--root", &root]);
    assert_eq!(code(&second_build), 0, "{}", stderr(&second_build));
    assert_eq!(generated(&dir), first);
    fs::remove_dir_all(&dir).unwrap();
}

/// Two months of records: a 2026-10 record that never changes, and a 2026-11 record the tests edit.
fn two_months(name: &str) -> PathBuf {
    let october = GOOD
        .replace("2026-11-27-example", "2026-10-05-older")
        .replace("2026-11-27", "2026-10-05");
    archive(
        name,
        &[
            ("2026-10/2026-10-05-older.md", &october),
            ("2026-11/2026-11-27-example.md", GOOD),
        ],
    )
}

#[test]
fn editing_one_record_rewrites_only_its_month_the_index_and_the_derived_files() {
    let dir = two_months("touched");
    let root = root_arg(&dir);
    assert_eq!(code(&mti(&["build", "--root", &root])), 0);
    let before = generated(&dir);
    let path = dir.join("records/2026-11/2026-11-27-example.md");
    fs::write(
        &path,
        GOOD.replace(
            "Code execution proof of concept: owner/name",
            "A changed example",
        ),
    )
    .unwrap();
    let rebuilt = mti(&["build", "--root", &root]);
    assert_eq!(code(&rebuilt), 0, "{}", stderr(&rebuilt));
    let after = generated(&dir);
    let touched: Vec<&String> = before
        .keys()
        .filter(|key| before[*key] != after[*key])
        .collect();
    assert_eq!(
        touched,
        [
            "dist/csv/2026-W48.csv",
            "dist/feed-recent.json",
            "dist/feed.atom",
            "dist/feed/2026-W48.jsonl",
            "dist/index.json",
            "dist/stix.json",
        ]
    );
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_build_writes_the_atom_feed_and_the_stix_bundle_and_checks_both() {
    let dir = archive("feeds", &[("2026-11/2026-11-27-example.md", GOOD)]);
    let root = root_arg(&dir);
    assert_eq!(code(&mti(&["build", "--root", &root])), 0);
    let xml = fs::read_to_string(dir.join("dist/feed.atom")).unwrap();
    let document = roxmltree::Document::parse(&xml).unwrap();
    assert!(document
        .root_element()
        .has_tag_name(("http://www.w3.org/2005/Atom", "feed")));
    assert!(xml.contains("records/2026-11/2026-11-27-example.md"));
    let bundle: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("dist/stix.json")).unwrap()).unwrap();
    assert_eq!(bundle["type"], "bundle");
    for name in ["dist/feed.atom", "dist/stix.json"] {
        let original = fs::read(dir.join(name)).unwrap();
        fs::write(dir.join(name), "stale").unwrap();
        let checked = mti(&["build", "--root", &root, "--check"]);
        assert_eq!(code(&checked), 1);
        assert!(stderr(&checked).contains(name), "{}", stderr(&checked));
        fs::write(dir.join(name), original).unwrap();
    }
    assert_eq!(code(&mti(&["stix", "--root", &root, "--check"])), 0);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn added_reports_what_it_dated_and_refuses_a_folder_without_git() {
    let dir = archive("added", &[("2026-11/2026-11-27-example.md", GOOD)]);
    let root = root_arg(&dir);
    let refused = mti(&["added", "--root", &root]);
    assert_eq!(code(&refused), 1);
    assert!(stderr(&refused).contains("git"));
    let git = |args: &[&str]| {
        let done = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.org"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .env("GIT_COMMITTER_DATE", "2026-12-01T12:00:00Z")
            .status()
            .unwrap();
        assert!(done.success());
    };
    git(&["init", "-q"]);
    git(&["add", "records"]);
    git(&["commit", "-qm", "add"]);
    let done = mti(&["added", "--root", &root]);
    assert_eq!(code(&done), 0, "{}", stderr(&done));
    assert!(stdout(&done).contains("Dated 1 records"));
    let text = fs::read_to_string(dir.join("records/2026-11/2026-11-27-example.md")).unwrap();
    assert!(text.contains("added = 2026-12-01\n"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_hand_edited_partition_or_a_wrong_index_hash_fails_the_check() {
    let dir = two_months("edited");
    let root = root_arg(&dir);
    assert_eq!(code(&mti(&["build", "--root", &root])), 0);
    let partition = dir.join("dist/feed/2026-W41.jsonl");
    let original = fs::read_to_string(&partition).unwrap();
    fs::write(&partition, original.replace("Example", "Edited")).unwrap();
    let checked = mti(&["build", "--root", &root, "--check"]);
    assert_eq!(code(&checked), 1);
    assert!(stderr(&checked).contains("dist/feed/2026-W41.jsonl"));
    fs::write(&partition, &original).unwrap();
    let index = dir.join("dist/index.json");
    let text = fs::read_to_string(&index).unwrap();
    let wrong = text.replacen(
        "\"sha256\": \"",
        "\"sha256\": \"0000000000000000000000000000000000000000000000000000000000000000",
        1,
    );
    fs::write(&index, wrong).unwrap();
    let checked = mti(&["build", "--root", &root, "--check"]);
    assert_eq!(code(&checked), 1);
    assert!(stderr(&checked).contains("dist/index.json"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_month_with_no_records_left_is_removed_by_the_build() {
    let dir = two_months("removed");
    let root = root_arg(&dir);
    assert_eq!(code(&mti(&["build", "--root", &root])), 0);
    fs::remove_file(dir.join("records/2026-10/2026-10-05-older.md")).unwrap();
    let rebuilt = mti(&["build", "--root", &root]);
    assert_eq!(code(&rebuilt), 0, "{}", stderr(&rebuilt));
    assert!(stdout(&rebuilt).contains("removed 2 stale ones"));
    assert!(!dir.join("dist/feed/2026-W41.jsonl").exists());
    assert!(!dir.join("dist/csv/2026-W41.csv").exists());
    let checked = mti(&["build", "--root", &root, "--check"]);
    assert_eq!(code(&checked), 0, "{}", stderr(&checked));
    fs::remove_dir_all(&dir).unwrap();
}
