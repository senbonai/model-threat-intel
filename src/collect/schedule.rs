//! The check schedule for a Hugging Face repository that could not be tested
//! because it was closed: gated, disabled or refused. Each repository keeps its
//! own schedule, counted from the day it was first found closed.
//!
//! The checks fall at these gaps: weekly for the first eight checks, then two
//! checks two weeks apart, then one check at each gap of three, four, five
//! weeks and so on, the gap widening by a week each time. There is no cap.

use crate::date::Date;

/// The number of weeks after the first-closed day at which check `check`
/// falls. Checks are counted from 1.
pub fn weeks_to_check(check: u32) -> Result<u64, String> {
    if check == 0 {
        return Err("checks are counted from 1".to_string());
    }
    let n = u64::from(check);
    Ok(match n {
        1..=8 => n,
        // Check 9 is ten weeks in (two weeks after week eight), and each later
        // gap is one week longer than the one before, starting at three weeks.
        _ => 9 + (n - 8) * (n - 7) / 2,
    })
}

/// The number of days after the first-closed day at which check `check` falls.
pub fn days_to_check(check: u32) -> Result<i64, String> {
    let weeks = weeks_to_check(check)?;
    i64::try_from(weeks)
        .ok()
        .and_then(|w| w.checked_mul(7))
        .ok_or_else(|| beyond_calendar(check))
}

/// The day of the next check for a repository that has had `checks_done`
/// checks so far. A repository with no checks yet is due its first check a
/// week after the day it was first found closed.
pub fn next_due(first_closed: Date, checks_done: u32) -> Result<Date, String> {
    let check = checks_done
        .checked_add(1)
        .ok_or_else(|| beyond_calendar(checks_done))?;
    let days = days_to_check(check)?;
    let due = first_closed
        .days_since_epoch()
        .checked_add(days)
        .ok_or_else(|| beyond_calendar(check))?;
    let last = Date::new(9999, 12, 31)?.days_since_epoch();
    if due > last {
        return Err(beyond_calendar(check));
    }
    Ok(Date::from_days_since_epoch(due))
}

fn beyond_calendar(check: u32) -> String {
    format!("check {check} of the schedule falls after 9999-12-31")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    #[test]
    fn the_first_eight_checks_are_weekly() {
        for check in 1..=8 {
            assert_eq!(weeks_to_check(check).unwrap(), u64::from(check));
        }
    }

    #[test]
    fn checks_nine_and_ten_are_two_weeks_apart() {
        assert_eq!(weeks_to_check(9).unwrap(), 10);
        assert_eq!(weeks_to_check(10).unwrap(), 12);
    }

    #[test]
    fn the_gap_after_that_widens_by_a_week_each_time() {
        assert_eq!(weeks_to_check(11).unwrap(), 15);
        for check in 12..=300 {
            let gap = weeks_to_check(check).unwrap() - weeks_to_check(check - 1).unwrap();
            assert_eq!(gap, u64::from(check - 8), "gap before check {check}");
        }
    }

    #[test]
    fn the_opening_sequence_matches_the_ruling() {
        let expected = [1u64, 2, 3, 4, 5, 6, 7, 8, 10, 12, 15, 19, 24, 30];
        for (index, weeks) in expected.iter().enumerate() {
            let check = u32::try_from(index + 1).unwrap();
            assert_eq!(weeks_to_check(check).unwrap(), *weeks, "check {check}");
        }
    }

    #[test]
    fn check_zero_is_refused() {
        assert!(weeks_to_check(0).unwrap_err().contains("counted from 1"));
        assert!(days_to_check(0).is_err());
        assert!(next_due(day("2026-12-25"), u32::MAX).is_err());
    }

    #[test]
    fn days_are_seven_times_the_weeks() {
        for check in 1..=200 {
            let weeks = weeks_to_check(check).unwrap();
            assert_eq!(days_to_check(check).unwrap(), 7 * weeks as i64);
        }
    }

    #[test]
    fn the_next_due_date_follows_the_checks_done() {
        let first = day("2026-12-25");
        let expected = [
            (0, "2027-01-01"),
            (1, "2027-01-08"),
            (7, "2027-02-19"),
            (8, "2027-03-05"),
            (9, "2027-03-19"),
            (10, "2027-04-09"),
        ];
        for (done, text) in expected {
            assert_eq!(
                next_due(first, done).unwrap().to_string(),
                text,
                "after {done} checks"
            );
        }
    }

    #[test]
    fn the_schedule_runs_past_any_year_without_a_cap() {
        let first = day("2026-12-25");
        let mut previous = first;
        for done in 0..400 {
            let due = next_due(first, done).unwrap();
            assert!(due > previous, "check {} not later", done + 1);
            previous = due;
        }
    }

    #[test]
    fn a_schedule_past_the_calendar_is_refused() {
        let late = day("9999-12-25");
        assert!(next_due(late, 0).unwrap_err().contains("9999-12-31"));
        assert_eq!(
            next_due(day("9999-12-20"), 0).unwrap().to_string(),
            "9999-12-27"
        );
        assert!(next_due(day("2026-12-25"), 2_000_000_000)
            .unwrap_err()
            .contains("falls after"));
        assert!(days_to_check(u32::MAX).unwrap_err().contains("falls after"));
    }
}
