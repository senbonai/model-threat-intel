//! Where the records come from. The validator and the builders read records
//! through [`RecordSource`], one file at a time, in sorted id order, so the
//! archive can grow without every record being held in memory at once.

use std::fs::{self, DirEntry};
use std::path::{Path, PathBuf};

use crate::date::Date;
use crate::Problem;

/// The largest record the reader will open. A record is ids and citations,
/// so anything near this size is not a record.
pub const MAX_RECORD_BYTES: u64 = 256 * 1024;

/// One record file as listed by a source, before its text is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordFile {
    pub path: PathBuf,
    /// The file name without its `.md` extension. A record's id must equal it.
    pub stem: String,
    /// The month folder the file sits in, such as `2026-11`.
    pub folder: String,
}

/// Lists record files in sorted id order and reads their text one at a time.
pub trait RecordSource {
    /// Lists every record file in sorted id order. The problems are layout faults
    /// (a stray file, a symbolic link, a folder with the wrong name); they do not stop the listing.
    fn files(&self) -> Result<(Vec<RecordFile>, Vec<Problem>), String>;

    /// Reads the text of one record file listed by [`RecordSource::files`].
    fn read(&self, file: &RecordFile) -> Result<String, String>;
}

/// The `records/` folder of an archive on disk.
pub struct FsRecords {
    dir: PathBuf,
}

impl FsRecords {
    /// The source for the `records/` folder under `root`.
    pub fn new(root: &Path) -> Self {
        FsRecords {
            dir: root.join("records"),
        }
    }
}

impl RecordSource for FsRecords {
    fn files(&self) -> Result<(Vec<RecordFile>, Vec<Problem>), String> {
        let (mut files, problems) = list(&self.dir)?;
        files.sort_by(|a, b| (&a.stem, &a.folder, &a.path).cmp(&(&b.stem, &b.folder, &b.path)));
        Ok((files, problems))
    }

    fn read(&self, file: &RecordFile) -> Result<String, String> {
        read_text(&file.path)
    }
}

fn problem(path: &Path, reason: String) -> Problem {
    Problem {
        path: path.to_path_buf(),
        reason,
    }
}

/// Lists the record files under `dir`, and flags anything that does not belong.
fn list(dir: &Path) -> Result<(Vec<RecordFile>, Vec<Problem>), String> {
    let meta = fs::symlink_metadata(dir).map_err(|e| {
        format!(
            "no records folder at {}: {e}; run from the archive root or pass --root",
            dir.display()
        )
    })?;
    if !meta.is_dir() {
        return Err(format!("{} is not a folder", dir.display()));
    }
    let mut files = Vec::new();
    let mut problems = Vec::new();
    for entry in sorted_entries(dir)? {
        let path = entry.path();
        let kind = entry_type(&entry, &path)?;
        if kind.is_symlink() {
            problems.push(problem(
                &path,
                "symbolic links are not allowed in records/".into(),
            ));
            continue;
        }
        if !kind.is_dir() {
            problems.push(problem(
                &path,
                "only month folders belong directly in records/".into(),
            ));
            continue;
        }
        let name = file_name(&path);
        if !is_month_folder(&name) {
            problems.push(problem(
                &path,
                "a folder in records/ must be named YYYY-MM".into(),
            ));
            continue;
        }
        for file in sorted_entries(&path)? {
            let file_path = file.path();
            let file_kind = entry_type(&file, &file_path)?;
            if file_kind.is_symlink() {
                problems.push(problem(
                    &file_path,
                    "symbolic links are not allowed in records/".into(),
                ));
            } else if !file_kind.is_file() {
                problems.push(problem(
                    &file_path,
                    "only record files belong in a month folder".into(),
                ));
            } else if file_path.extension().and_then(|e| e.to_str()) != Some("md") {
                problems.push(problem(&file_path, "record files must end in .md".into()));
            } else if !file_name(&file_path).is_ascii() {
                problems.push(problem(
                    &file_path,
                    "record file names must be ASCII".into(),
                ));
            } else {
                let stem = file_path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                files.push(RecordFile {
                    path: file_path,
                    stem,
                    folder: name.clone(),
                });
            }
        }
    }
    Ok((files, problems))
}

fn sorted_entries(dir: &Path) -> Result<Vec<DirEntry>, String> {
    let read = fs::read_dir(dir).map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
    let mut entries = read
        .collect::<Result<Vec<DirEntry>, std::io::Error>>()
        .map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
    entries.sort_by_key(|entry| entry.file_name());
    Ok(entries)
}

fn entry_type(entry: &DirEntry, path: &Path) -> Result<fs::FileType, String> {
    entry
        .file_type()
        .map_err(|e| format!("cannot read the type of {}: {e}", path.display()))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn is_month_folder(name: &str) -> bool {
    match Date::parse(&format!("{name}-01")) {
        Ok(date) => date.month_folder() == name,
        Err(_) => false,
    }
}

fn read_text(path: &Path) -> Result<String, String> {
    let meta =
        fs::symlink_metadata(path).map_err(|e| format!("cannot read the file details: {e}"))?;
    if meta.len() > MAX_RECORD_BYTES {
        return Err(format!(
            "the file is {} bytes, over the {MAX_RECORD_BYTES} byte limit",
            meta.len()
        ));
    }
    fs::read_to_string(path).map_err(|e| format!("cannot read the file as UTF-8 text: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mti-source-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn files_are_listed_in_sorted_id_order_across_folders() {
        let root = temp("order");
        for (folder, name) in [
            ("2026-12", "2026-12-01-b.md"),
            ("2026-11", "2026-11-30-z.md"),
            ("2026-11", "2026-11-02-a.md"),
        ] {
            fs::create_dir_all(root.join("records").join(folder)).unwrap();
            fs::write(root.join("records").join(folder).join(name), "x").unwrap();
        }
        let (files, problems) = FsRecords::new(&root).files().unwrap();
        assert!(problems.is_empty());
        let stems: Vec<&str> = files.iter().map(|f| f.stem.as_str()).collect();
        assert_eq!(stems, ["2026-11-02-a", "2026-11-30-z", "2026-12-01-b"]);
        assert_eq!(files[0].folder, "2026-11");
        let text = FsRecords::new(&root).read(&files[2]).unwrap();
        assert_eq!(text, "x");
    }

    #[test]
    fn layout_faults_are_problems_not_errors() {
        let root = temp("layout");
        let records = root.join("records");
        fs::create_dir_all(records.join("2026-11")).unwrap();
        fs::write(records.join("2026-11").join("notes.txt"), "x").unwrap();
        fs::write(records.join("stray.md"), "x").unwrap();
        fs::create_dir_all(records.join("misc")).unwrap();
        fs::create_dir_all(records.join("2026-11").join("sub")).unwrap();
        let (files, problems) = FsRecords::new(&root).files().unwrap();
        assert!(files.is_empty());
        let reasons: Vec<&str> = problems.iter().map(|p| p.reason.as_str()).collect();
        assert!(reasons.contains(&"record files must end in .md"));
        assert!(reasons.contains(&"only month folders belong directly in records/"));
        assert!(reasons.contains(&"a folder in records/ must be named YYYY-MM"));
        assert!(reasons.contains(&"only record files belong in a month folder"));
    }

    #[test]
    fn the_name_predicates_cover_their_branches() {
        assert!(is_month_folder("2026-11"));
        assert!(!is_month_folder("2026-13"));
        assert!(!is_month_folder("2026-1"));
        assert!(!is_month_folder("20261-1"));
        assert_eq!(file_name(Path::new("/a/b.md")), "b.md");
        assert_eq!(file_name(Path::new("/")), "");
    }

    #[test]
    fn a_missing_records_folder_is_an_error() {
        let root = temp("missing");
        let reason = FsRecords::new(&root).files().unwrap_err();
        assert!(reason.starts_with("no records folder at "), "{reason}");
    }

    #[test]
    fn a_records_path_that_is_a_file_is_an_error() {
        let root = temp("notdir");
        fs::write(root.join("records"), "x").unwrap();
        let reason = FsRecords::new(&root).files().unwrap_err();
        assert!(reason.ends_with("is not a folder"), "{reason}");
    }

    #[test]
    fn a_file_over_the_limit_is_an_error_naming_the_size() {
        let root = temp("big");
        let path = root.join("big.md");
        fs::write(&path, vec![b'a'; (MAX_RECORD_BYTES + 1) as usize]).unwrap();
        let file = RecordFile {
            path,
            stem: "big".into(),
            folder: "2026-11".into(),
        };
        let reason = FsRecords::new(&root).read(&file).unwrap_err();
        assert!(reason.contains("over the"), "{reason}");
    }

    #[test]
    fn a_file_that_is_not_utf8_is_an_error() {
        let root = temp("utf8");
        let path = root.join("bad.md");
        fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        let file = RecordFile {
            path,
            stem: "bad".into(),
            folder: "2026-11".into(),
        };
        let reason = FsRecords::new(&root).read(&file).unwrap_err();
        assert!(
            reason.starts_with("cannot read the file as UTF-8 text: "),
            "{reason}"
        );
    }

    #[test]
    fn a_file_that_cannot_be_read_has_its_details_named() {
        let root = temp("gone");
        let file = RecordFile {
            path: root.join("gone.md"),
            stem: "gone".into(),
            folder: "2026-11".into(),
        };
        let reason = FsRecords::new(&root).read(&file).unwrap_err();
        assert!(
            reason.starts_with("cannot read the file details: "),
            "{reason}"
        );
    }
}
