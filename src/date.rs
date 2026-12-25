//! Calendar dates in the form YYYY-MM-DD, checked for real days.

use std::fmt;

/// A calendar day. The field order makes the derived ordering chronological.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// Builds a date, refusing months and days that do not exist.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Date, String> {
        if !(1..=12).contains(&month) {
            return Err(format!("month {month} is not between 1 and 12"));
        }
        let longest = days_in_month(year, month);
        if day == 0 || day > longest {
            return Err(format!("day {day} does not exist in {year:04}-{month:02}"));
        }
        Ok(Date { year, month, day })
    }

    /// Parses exactly ten characters in the form YYYY-MM-DD.
    pub fn parse(text: &str) -> Result<Date, String> {
        let shaped = text.len() == 10
            && text.bytes().enumerate().all(|(i, b)| {
                if i == 4 || i == 7 {
                    b == b'-'
                } else {
                    b.is_ascii_digit()
                }
            });
        if !shaped {
            return Err(format!("'{text}' is not a date in YYYY-MM-DD form"));
        }
        let year = text[0..4]
            .parse::<i32>()
            .map_err(|e| format!("year in '{text}': {e}"))?;
        let month = text[5..7]
            .parse::<u8>()
            .map_err(|e| format!("month in '{text}': {e}"))?;
        let day = text[8..10]
            .parse::<u8>()
            .map_err(|e| format!("day in '{text}': {e}"))?;
        Date::new(year, month, day)
    }

    /// The month folder this day belongs in, as YYYY-MM.
    pub fn month_folder(&self) -> String {
        format!("{:04}-{:02}", self.year, self.month)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if is_leap(year) => 29,
        _ => 28,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_real_day() {
        let d = Date::parse("2026-11-27").unwrap();
        assert_eq!(d.to_string(), "2026-11-27");
        assert_eq!(d.month_folder(), "2026-11");
    }

    #[test]
    fn rejects_bad_shapes() {
        assert!(Date::parse("2026-11-2").is_err());
        assert!(Date::parse("2026/11/27").is_err());
        assert!(Date::parse("20261127xx").is_err());
        assert!(Date::parse("abcd-ef-gh").is_err());
    }

    #[test]
    fn rejects_days_that_do_not_exist() {
        assert!(Date::parse("2026-02-29").is_err());
        assert!(Date::parse("2026-13-01").is_err());
        assert!(Date::parse("2026-04-31").is_err());
        assert!(Date::parse("2026-01-00").is_err());
    }

    #[test]
    fn leap_years_follow_the_gregorian_rule() {
        assert!(Date::parse("2028-02-29").is_ok());
        assert!(Date::parse("2000-02-29").is_ok());
        assert!(Date::parse("1900-02-29").is_err());
    }

    #[test]
    fn orders_chronologically() {
        let early = Date::parse("2026-01-31").unwrap();
        let late = Date::parse("2026-02-01").unwrap();
        assert!(early < late);
    }
}
