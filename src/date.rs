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

    /// The ISO week that holds this day, as its week-based year and week number. A week
    /// starts on a Monday, and week 1 is the one with the year's first Thursday, so the
    /// week-based year can differ from the calendar year at either end of a year.
    pub fn iso_week(&self) -> (i32, u32) {
        let days = self.days_since_epoch();
        // 1970-01-01 was a Thursday, so this is 0 for a Monday up to 6 for a Sunday.
        let from_monday = (days + 3).rem_euclid(7);
        let thursday = Date::from_days_since_epoch(days - from_monday + 3);
        let jan1 = Date {
            year: thursday.year,
            month: 1,
            day: 1,
        };
        let week = (thursday.days_since_epoch() - jan1.days_since_epoch()) / 7 + 1;
        (thursday.year, week as u32)
    }

    /// The year of the day.
    pub fn year(&self) -> i32 {
        self.year
    }

    /// The month of the day, from 1 to 12.
    pub fn month(&self) -> u8 {
        self.month
    }

    /// The day of the month, from 1 to 31.
    pub fn day(&self) -> u8 {
        self.day
    }

    /// Days since 1970-01-01 (proleptic Gregorian, negative before it).
    pub fn days_since_epoch(&self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The day `days` after 1970-01-01.
    pub fn from_days_since_epoch(days: i64) -> Date {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        Date {
            year: year as i32,
            month: month as u8,
            day: day as u8,
        }
    }

    /// Reads the day from an RFC 2822 date, as RSS feeds write them
    /// (for example "Wed, 16 Dec 2026 22:29:59 +0000"). `None` when it is not one.
    pub fn parse_rfc2822(text: &str) -> Option<Date> {
        let mut words = text.split_whitespace();
        let mut first = words.next()?;
        if first.ends_with(',') {
            first = words.next()?;
        }
        let day: u8 = first.parse().ok()?;
        let month = match words.next()?.to_ascii_lowercase().as_str() {
            "jan" => 1,
            "feb" => 2,
            "mar" => 3,
            "apr" => 4,
            "may" => 5,
            "jun" => 6,
            "jul" => 7,
            "aug" => 8,
            "sep" => 9,
            "oct" => 10,
            "nov" => 11,
            "dec" => 12,
            _ => return None,
        };
        let year: i32 = words.next()?.parse().ok()?;
        Date::new(year, month, day).ok()
    }

    /// The day `days` before this one.
    pub fn minus_days(&self, days: i64) -> Date {
        Date::from_days_since_epoch(self.days_since_epoch() - days)
    }

    /// Today in UTC, from the system clock.
    pub fn today_utc() -> Result<Date, String> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| format!("the system clock is before 1970: {e}"))?;
        let days = (now.as_secs() / 86_400) as i64;
        Ok(Date::from_days_since_epoch(days))
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// The time now as `YYYY-MM-DDTHH:MM:SSZ`, on the day given.
pub fn stamp_on(day: Date) -> Result<String, String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| format!("the system clock is before 1970: {e}"))?;
    let secs = now.as_secs() % 86_400;
    Ok(format!(
        "{day}T{:02}:{:02}:{:02}Z",
        secs / 3600,
        secs / 60 % 60,
        secs % 60
    ))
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
    fn iso_weeks_follow_the_thursday_rule_at_the_year_ends() {
        let week = |text: &str| Date::parse(text).unwrap().iso_week();
        assert_eq!(week("2026-01-01"), (2026, 1));
        assert_eq!(week("2024-12-30"), (2025, 1));
        assert_eq!(week("2026-12-28"), (2026, 53));
        assert_eq!(week("2027-01-03"), (2026, 53));
        assert_eq!(week("2027-01-04"), (2027, 1));
        assert_eq!(week("2026-12-26"), (2026, 52));
    }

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
    fn epoch_days_round_trip_across_leap_days_and_before_1970() {
        let epoch = Date::parse("1970-01-01").unwrap();
        assert_eq!(epoch.days_since_epoch(), 0);
        for text in ["2026-12-25", "2000-02-29", "1969-12-31", "1900-03-01"] {
            let d = Date::parse(text).unwrap();
            assert_eq!(
                Date::from_days_since_epoch(d.days_since_epoch()),
                d,
                "{text}"
            );
        }
        assert_eq!(Date::parse("1969-12-31").unwrap().days_since_epoch(), -1);
    }

    #[test]
    fn minus_days_crosses_month_and_year() {
        let d = Date::parse("2026-01-03").unwrap();
        assert_eq!(d.minus_days(14).to_string(), "2025-12-20");
        assert_eq!(d.minus_days(0), d);
    }

    #[test]
    fn reads_rfc_2822_dates_from_feeds() {
        assert_eq!(
            Date::parse_rfc2822("Wed, 16 Dec 2026 22:29:59 +0000")
                .unwrap()
                .to_string(),
            "2026-12-16"
        );
        assert_eq!(
            Date::parse_rfc2822("5 Jan 2025 10:00:00 GMT")
                .unwrap()
                .to_string(),
            "2025-01-05"
        );
        assert!(Date::parse_rfc2822("").is_none());
        assert!(Date::parse_rfc2822("Wed,").is_none());
        assert!(Date::parse_rfc2822("Wed, xx Dec 2026").is_none());
        assert!(Date::parse_rfc2822("Wed, 16 Smarch 2026").is_none());
        assert!(Date::parse_rfc2822("16 Dec").is_none());
        assert!(Date::parse_rfc2822("16 Dec yyyy").is_none());
        assert!(Date::parse_rfc2822("31 Feb 2026").is_none());
    }

    #[test]
    fn a_stamp_is_a_utc_time_on_the_day_given() {
        let day = Date::parse("2026-12-29").unwrap();
        let stamp = stamp_on(day).unwrap();
        assert_eq!(
            (stamp.len(), &stamp[..11], &stamp[19..]),
            (20, "2026-12-29T", "Z")
        );
    }

    #[test]
    fn today_is_a_real_day_after_2026() {
        let today = Date::today_utc().unwrap();
        assert!(today > Date::parse("2026-01-01").unwrap());
    }

    #[test]
    fn orders_chronologically() {
        let early = Date::parse("2026-01-31").unwrap();
        let late = Date::parse("2026-02-01").unwrap();
        assert!(early < late);
    }
}
