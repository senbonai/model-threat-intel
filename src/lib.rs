//! Validator and builder for the model threat intelligence archive.
//!
//! The archive is a set of Markdown records with a TOML header. This crate
//! checks every record against the schema and the category taxonomy, and
//! builds the generated files (`dist/`, the README section) from them.

pub mod added;
pub mod atom;
pub mod build;
pub mod charts;
pub mod cli;
pub mod collect;
pub mod date;
pub mod defang;
pub mod drift;
pub mod evidence;
pub mod fields;
pub mod generate;
pub mod guard;
pub mod indicators;
pub mod migrate;
pub mod mitre;
pub mod record;
pub mod seed;
pub mod source;
pub mod stix;
pub mod taxonomy;
pub mod validate;

use std::fmt;
use std::path::PathBuf;

/// One problem found in the archive, with the file it belongs to.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Problem {
    pub path: PathBuf,
    pub reason: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.reason)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_problem_shows_its_file_and_reason() {
        let problem = Problem {
            path: PathBuf::from("records/2026-11/x.md"),
            reason: "is missing a field".into(),
        };
        assert_eq!(
            problem.to_string(),
            "records/2026-11/x.md: is missing a field"
        );
    }
}
