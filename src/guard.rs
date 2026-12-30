//! The content guard. A record carries ids, hashes, counts and citations.
//! It never carries a payload, template text, code or a command, so any of
//! those shapes is refused before the file is accepted.
//!
//! A record title and its summary describe a threat in words, so they are
//! exempt from the command phrase check. Every other check covers the whole
//! file, and the command phrase check covers everything except those two
//! descriptions.

/// Phrases that only appear in commands or in shell and loader text.
const COMMAND_PHRASES: [&str; 12] = [
    "powershell",
    "invoke-webrequest",
    "iex ",
    "iex(",
    "curl ",
    "wget ",
    "base64 -d",
    "/bin/sh",
    "/bin/bash",
    "bash -c",
    "cmd /c",
    "os.system",
];

/// A base64 run this long that is not plain hex is treated as an encoded payload.
const BASE64_RUN: usize = 80;

/// Shapes that no part of a record may carry: fences, shell prompts, dunder
/// names and encoded runs. Returns one reason per shape found, empty when clean.
pub fn scan(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    if text.contains("```") {
        found.push("contains a code fence".into());
    }
    if text.lines().any(|line| line.trim_start().starts_with("$ ")) {
        found.push("has a line that starts like a shell prompt".into());
    }
    if has_dunder_name(text) {
        found.push("contains a dunder name such as __import__".into());
    }
    if has_encoded_run(text) {
        found.push("contains a long base64 run".into());
    }
    found
}

/// Command phrases, checked on everything except the title and the summary.
pub fn scan_commands(text: &str) -> Vec<String> {
    let lower = text.to_ascii_lowercase();
    COMMAND_PHRASES
        .iter()
        .filter(|phrase| lower.contains(*phrase))
        .map(|phrase| format!("contains the command text '{}'", phrase.trim()))
        .collect()
}

/// The text with the title line and the Summary section removed.
pub fn outside_descriptions(text: &str) -> String {
    let mut out = String::new();
    let mut in_summary = false;
    for line in text.lines() {
        if line.starts_with("## ") {
            in_summary = line.trim_end() == "## Summary";
        }
        if in_summary
            || line.starts_with("title = ")
            || line.starts_with("public_line = ")
            || line.starts_with("affected_who = ")
        {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Whether the text holds a run of hex digits with the length of a file hash. A commit or page
/// id inside a web address is not one, unless it is 64 digits or more.
pub fn holds_file_hash(text: &str) -> bool {
    text.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | ';'))
        .any(|token| {
            let address = ["https://", "http://", "hxxps://", "hxxp://"]
                .iter()
                .any(|scheme| token.contains(scheme));
            token
                .split(|c: char| !c.is_ascii_hexdigit())
                .any(|run| run.len() >= 64 || (!address && matches!(run.len(), 32 | 40 | 56)))
        })
}

fn has_dunder_name(text: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .any(|token| token.len() > 4 && token.starts_with("__") && token.ends_with("__"))
}

fn has_encoded_run(text: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '='))
        .any(|run| run.len() >= BASE64_RUN && run.bytes().any(|b| !b.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_prose_is_clean() {
        assert!(scan("A model that runs code when it is loaded.").is_empty());
        assert!(scan_commands("A model that runs code when it is loaded.").is_empty());
    }

    #[test]
    fn command_phrases_are_refused_by_the_command_check() {
        let found = scan_commands("Run powershell now and then iex and curl and wget and sh");
        assert!(found.iter().any(|f| f.contains("powershell")));
        assert!(found.iter().any(|f| f.contains("'iex'")));
        assert!(found.iter().any(|f| f.contains("'curl'")));
        assert!(found.iter().any(|f| f.contains("'wget'")));
    }

    #[test]
    fn command_phrases_are_not_part_of_the_shape_scan() {
        assert!(scan("Run powershell and curl now").is_empty());
    }

    #[test]
    fn every_phrase_in_the_list_is_caught() {
        for phrase in COMMAND_PHRASES {
            assert!(
                !scan_commands(&format!("x {phrase} y")).is_empty(),
                "{phrase}"
            );
        }
    }

    #[test]
    fn code_fences_and_prompts_are_refused() {
        assert!(scan("text\n```\nx\n```")
            .iter()
            .any(|f| f.contains("fence")));
        assert!(scan("$ ls -la").iter().any(|f| f.contains("prompt")));
        assert!(!scan("costs $ 5").iter().any(|f| f.contains("prompt")));
    }

    #[test]
    fn dunder_names_are_refused_but_not_plain_underscores() {
        assert!(scan("calls __import__ here")
            .iter()
            .any(|f| f.contains("dunder")));
        assert!(scan("__").is_empty());
        assert!(scan("a_b and _c_").is_empty());
    }

    #[test]
    fn long_encoded_runs_are_refused_but_hashes_are_not() {
        let encoded = "QUFB".repeat(30);
        assert!(scan(&encoded).iter().any(|f| f.contains("base64")));
        let long_hex = "0123456789abcdef".repeat(8);
        assert!(scan(&format!("digest {long_hex}")).is_empty());
        let short = "Q".repeat(20);
        assert!(scan(&short).is_empty());
    }

    #[test]
    fn a_file_hash_is_found_by_its_length() {
        for length in [32, 40, 56, 64, 128] {
            let text = format!("seen as {}.", "a".repeat(length));
            assert!(holds_file_hash(&text), "{length}");
        }
        for length in [8, 37, 63] {
            assert!(!holds_file_hash(&"a".repeat(length)), "{length}");
        }
    }

    #[test]
    fn an_id_in_a_web_address_is_not_a_file_hash_unless_it_is_that_long() {
        let commit = "a".repeat(40);
        assert!(!holds_file_hash(&format!(
            "- GitHub: https://example.org/commit/{commit}"
        )));
        assert!(!holds_file_hash(&format!(
            "http://example.org/{}",
            "b".repeat(32)
        )));
        assert!(holds_file_hash(&format!(
            "https://example.org/{}",
            "c".repeat(64)
        )));
        assert!(holds_file_hash(&format!("https://example.org/x {commit}")));
        assert!(!holds_file_hash(&format!(
            "hxxps://example[.]org/commit/{commit}"
        )));
    }

    #[test]
    fn descriptions_are_removed_from_the_command_surface() {
        let text = "+++\ntitle = \"Run powershell\"\n+++\n\n## Summary\nUses curl here.\n\n## Sources\n\nsee powershell\n";
        let surface = outside_descriptions(text);
        assert!(!surface.contains("title ="));
        assert!(!surface.contains("curl"));
        assert!(surface.contains("see powershell"));
        assert!(!scan_commands(&surface).is_empty());
        assert!(scan_commands(&outside_descriptions("## Summary\nx curl y\n")).is_empty());
    }
}
