//! The content guard. A record carries ids, hashes, counts and citations.
//! It never carries a payload, template text, code or a command, so any of
//! those shapes is refused before the file is accepted.

/// Phrases that only appear in commands or in shell and loader text.
const SHELL_PHRASES: [&str; 12] = [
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

/// Returns one reason for each shape the text contains. Empty means clean.
pub fn scan(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let lower = text.to_ascii_lowercase();
    for phrase in SHELL_PHRASES {
        if lower.contains(phrase) {
            found.push(format!("contains the command text '{}'", phrase.trim()));
        }
    }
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
    }

    #[test]
    fn command_phrases_are_refused() {
        let found = scan("Run powershell now and then iex and curl and wget and sh");
        assert!(found.iter().any(|f| f.contains("powershell")));
        assert!(found.iter().any(|f| f.contains("'iex'")));
        assert!(found.iter().any(|f| f.contains("'curl'")));
        assert!(found.iter().any(|f| f.contains("'wget'")));
    }

    #[test]
    fn every_phrase_in_the_list_is_caught() {
        for phrase in SHELL_PHRASES {
            assert!(!scan(&format!("x {phrase} y")).is_empty(), "{phrase}");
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
}
