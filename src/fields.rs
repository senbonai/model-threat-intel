//! Typed reads from a parsed TOML table. Each error names the field.

use toml::{Table, Value};

use crate::date::Date;

pub fn string(table: &Table, key: &str) -> Result<String, String> {
    match table.get(key) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("field '{key}' must be text")),
        None => Err(format!("field '{key}' is missing")),
    }
}

/// Text that may be left out. A missing field reads as empty text.
pub fn optional_string(table: &Table, key: &str) -> Result<String, String> {
    match table.get(key) {
        None => Ok(String::new()),
        Some(_) => string(table, key),
    }
}

/// Text that may be left out. Absent reads as `None`; present text must be text.
pub fn text_if_present(table: &Table, key: &str) -> Result<Option<String>, String> {
    match table.get(key) {
        None => Ok(None),
        Some(_) => string(table, key).map(Some),
    }
}

pub fn boolean(table: &Table, key: &str) -> Result<bool, String> {
    match table.get(key) {
        Some(Value::Boolean(b)) => Ok(*b),
        Some(_) => Err(format!("field '{key}' must be true or false")),
        None => Err(format!("field '{key}' is missing")),
    }
}

pub fn date(table: &Table, key: &str) -> Result<Date, String> {
    match table.get(key) {
        Some(Value::Datetime(when)) => {
            Date::parse(&when.to_string()).map_err(|e| format!("field '{key}': {e}"))
        }
        Some(_) => Err(format!("field '{key}' must be a date such as 2026-11-27")),
        None => Err(format!("field '{key}' is missing")),
    }
}

/// A list of text. A missing list reads as empty.
pub fn strings(table: &Table, key: &str) -> Result<Vec<String>, String> {
    match table.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item {
                Value::String(s) => Ok(s.clone()),
                _ => Err(format!("every item of '{key}' must be text")),
            })
            .collect(),
        Some(_) => Err(format!("field '{key}' must be a list")),
    }
}

/// A list of tables such as `[[sources]]`. A missing list reads as empty.
pub fn tables<'a>(table: &'a Table, key: &str) -> Result<Vec<&'a Table>, String> {
    match table.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item {
                Value::Table(t) => Ok(t),
                _ => Err(format!("every item of '{key}' must be a table")),
            })
            .collect(),
        Some(_) => Err(format!("field '{key}' must be a list of tables")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(text: &str) -> Table {
        text.parse().unwrap()
    }

    #[test]
    fn reads_each_type_and_names_the_field_on_error() {
        let t = table(
            "s = \"x\"\nb = true\nd = 2026-11-27\nl = [\"a\"]\nn = 3\nlist = [{ k = 1 }]\nbad = [1]\n",
        );
        assert_eq!(string(&t, "s").unwrap(), "x");
        assert!(boolean(&t, "b").unwrap());
        assert_eq!(date(&t, "d").unwrap().to_string(), "2026-11-27");
        assert_eq!(strings(&t, "l").unwrap(), vec!["a".to_string()]);
        assert_eq!(tables(&t, "list").unwrap().len(), 1);
        assert!(string(&t, "n").unwrap_err().contains("'n'"));
        assert!(string(&t, "nope")
            .unwrap_err()
            .contains("'nope' is missing"));
        assert!(boolean(&t, "s").unwrap_err().contains("'s'"));
        assert!(boolean(&t, "nope").is_err());
        assert!(date(&t, "s").unwrap_err().contains("'s'"));
        assert!(date(&t, "nope").is_err());
        assert!(strings(&t, "n").is_err());
        assert!(strings(&t, "bad").unwrap_err().contains("text"));
        assert!(tables(&t, "l").unwrap_err().contains("must be a table"));
        assert!(tables(&t, "n").unwrap_err().contains("list of tables"));
        assert!(tables(&t, "bad").is_err());
    }

    #[test]
    fn optional_reads_are_empty_when_missing() {
        let t = table("x = 1\n");
        assert_eq!(optional_string(&t, "nope").unwrap(), "");
        assert!(optional_string(&t, "x").is_err());
        assert!(strings(&t, "nope").unwrap().is_empty());
        assert!(tables(&t, "nope").unwrap().is_empty());
    }

    #[test]
    fn text_that_may_be_left_out_is_none_when_absent() {
        let t = table("s = \"x\"\nn = 3\n");
        assert_eq!(text_if_present(&t, "s").unwrap(), Some("x".to_string()));
        assert_eq!(text_if_present(&t, "nope").unwrap(), None);
        assert!(text_if_present(&t, "n").unwrap_err().contains("'n'"));
    }

    #[test]
    fn a_date_with_a_time_is_refused() {
        let t = table("d = 2026-11-27T10:00:00\n");
        assert!(date(&t, "d").is_err());
    }
}
