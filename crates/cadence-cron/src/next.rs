use chrono::{DateTime, Duration, Utc, Timelike};
use cadence_models::CronSchedule;

/// Calculate the next N datetimes that match the schedule, starting from `after`.
/// Searches up to 527040 minutes ahead (approximately 1 year).
///
/// Returns an empty vec if count is 0 or no matches are found within the search window.
pub fn next_runs(
    schedule: &CronSchedule,
    after: &DateTime<Utc>,
    count: usize,
) -> Vec<DateTime<Utc>> {
    if count == 0 {
        return vec![];
    }

    let mut results = Vec::with_capacity(count);
    let mut current = *after;

    // Search up to 527040 minutes (1 year)
    for _ in 0..527040 {
        current = current + Duration::minutes(1);
        // Zero out seconds and nanoseconds for clean minute boundaries
        let candidate = current
            .with_second(0)
            .unwrap_or(current)
            .with_nanosecond(0)
            .unwrap_or(current);
        if crate::matches(schedule, &candidate) {
            results.push(candidate);
            if results.len() >= count {
                break;
            }
        }
    }

    results
}

/// Calculate just the next single run time after the given datetime.
/// Returns None if no match is found within approximately 1 year.
pub fn next_run(schedule: &CronSchedule, after: &DateTime<Utc>) -> Option<DateTime<Utc>> {
    next_runs(schedule, after, 1).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use cadence_models::CronField;

    fn schedule(
        minute: CronField,
        hour: CronField,
        dom: CronField,
        month: CronField,
        dow: CronField,
    ) -> CronSchedule {
        CronSchedule {
            minute,
            hour,
            day_of_month: dom,
            month,
            day_of_week: dow,
            raw: String::new(),
        }
    }

    #[test]
    fn test_next_run_daily_at_9() {
        // "0 9 * * *" after Monday 10:00 → Tuesday 9:00
        let s = schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        // Monday 2024-01-08 10:00 UTC
        let after = Utc.with_ymd_and_hms(2024, 1, 8, 10, 0, 0).unwrap();
        let next = next_run(&s, &after).unwrap();
        assert_eq!(next, Utc.with_ymd_and_hms(2024, 1, 9, 9, 0, 0).unwrap());
    }

    #[test]
    fn test_next_runs_daily_at_9_count_3() {
        // "0 9 * * *" after Monday 10:00, count=3 → Tue, Wed, Thu at 9:00
        let s = schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let after = Utc.with_ymd_and_hms(2024, 1, 8, 10, 0, 0).unwrap();
        let runs = next_runs(&s, &after, 3);
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0], Utc.with_ymd_and_hms(2024, 1, 9, 9, 0, 0).unwrap());
        assert_eq!(runs[1], Utc.with_ymd_and_hms(2024, 1, 10, 9, 0, 0).unwrap());
        assert_eq!(runs[2], Utc.with_ymd_and_hms(2024, 1, 11, 9, 0, 0).unwrap());
    }

    #[test]
    fn test_next_runs_count_zero() {
        let s = schedule(
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let after = Utc.with_ymd_and_hms(2024, 1, 8, 10, 0, 0).unwrap();
        let runs = next_runs(&s, &after, 0);
        assert!(runs.is_empty());
    }

    #[test]
    fn test_next_run_monday_only() {
        // "0 9 * * 1" after Tuesday 10:00 → next Monday 9:00
        let s = schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Any,
            CronField::Any,
            CronField::Value(1),
        );
        // Tuesday 2024-01-09 10:00 UTC
        let after = Utc.with_ymd_and_hms(2024, 1, 9, 10, 0, 0).unwrap();
        let runs = next_runs(&s, &after, 2);
        assert_eq!(runs.len(), 2);
        // Next Monday 2024-01-15
        assert_eq!(runs[0], Utc.with_ymd_and_hms(2024, 1, 15, 9, 0, 0).unwrap());
        // Monday after that 2024-01-22
        assert_eq!(runs[1], Utc.with_ymd_and_hms(2024, 1, 22, 9, 0, 0).unwrap());
    }

    #[test]
    fn test_next_run_across_midnight() {
        // "0 2 * * *" after 23:00 → next day at 2:00
        let s = schedule(
            CronField::Value(0),
            CronField::Value(2),
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let after = Utc.with_ymd_and_hms(2024, 1, 8, 23, 0, 0).unwrap();
        let next = next_run(&s, &after).unwrap();
        assert_eq!(next, Utc.with_ymd_and_hms(2024, 1, 9, 2, 0, 0).unwrap());
    }

    #[test]
    fn test_next_run_across_month_boundary() {
        // "0 9 1 * *" — first of every month at 9:00
        let s = schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Value(1),
            CronField::Any,
            CronField::Any,
        );
        // January 31 at 10:00
        let after = Utc.with_ymd_and_hms(2024, 1, 31, 10, 0, 0).unwrap();
        let next = next_run(&s, &after).unwrap();
        assert_eq!(next, Utc.with_ymd_and_hms(2024, 2, 1, 9, 0, 0).unwrap());
    }

    #[test]
    fn test_next_run_every_15_minutes() {
        // "*/15 * * * *" after 10:07 → 10:15
        let s = schedule(
            CronField::Step(15),
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let after = Utc.with_ymd_and_hms(2024, 1, 8, 10, 7, 0).unwrap();
        let next = next_run(&s, &after).unwrap();
        assert_eq!(next, Utc.with_ymd_and_hms(2024, 1, 8, 10, 15, 0).unwrap());
    }

    #[test]
    fn test_next_run_seconds_zeroed() {
        // Results should always have 0 seconds and 0 nanoseconds
        let s = schedule(
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let after = Utc.with_ymd_and_hms(2024, 1, 8, 10, 7, 45).unwrap();
        let next = next_run(&s, &after).unwrap();
        assert_eq!(next.second(), 0);
        assert_eq!(next.nanosecond(), 0);
    }

    #[test]
    fn test_matches_consistent_with_next_runs() {
        // Every result from next_runs should pass the matches check
        let s = schedule(
            CronField::Value(30),
            CronField::Value(14),
            CronField::Any,
            CronField::Any,
            CronField::List(vec![0, 6]),
        );
        let after = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let runs = next_runs(&s, &after, 5);
        assert_eq!(runs.len(), 5);
        for run in &runs {
            assert!(
                crate::matches(&s, run),
                "next_runs result {:?} should match the schedule",
                run
            );
        }
    }

    #[test]
    fn test_next_run_step_7() {
        // "*/7 * * * *" — matches 0, 7, 14, 21, 28, 35, 42, 49, 56
        let s = schedule(
            CronField::Step(7),
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let after = Utc.with_ymd_and_hms(2024, 1, 8, 10, 0, 0).unwrap();
        let next = next_run(&s, &after).unwrap();
        // Next match after :00 is :07
        assert_eq!(next, Utc.with_ymd_and_hms(2024, 1, 8, 10, 7, 0).unwrap());
    }

    #[test]
    fn test_next_run_across_year_boundary() {
        // "0 0 1 1 *" — midnight on January 1st
        let s = schedule(
            CronField::Value(0),
            CronField::Value(0),
            CronField::Value(1),
            CronField::Value(1),
            CronField::Any,
        );
        let after = Utc.with_ymd_and_hms(2024, 12, 31, 23, 0, 0).unwrap();
        let next = next_run(&s, &after).unwrap();
        assert_eq!(next, Utc.with_ymd_and_hms(2025, 1, 1, 0, 0, 0).unwrap());
    }

    #[test]
    fn test_next_run_before_same_day_match() {
        // "0 9 * * *" at 8:00 → same day 9:00
        let s = schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let after = Utc.with_ymd_and_hms(2024, 1, 8, 8, 0, 0).unwrap();
        let next = next_run(&s, &after).unwrap();
        assert_eq!(next, Utc.with_ymd_and_hms(2024, 1, 8, 9, 0, 0).unwrap());
    }

    #[test]
    fn test_next_run_every_6_hours() {
        // "0 */6 * * *" after 10:00 → 12:00 (next hour divisible by 6)
        let s = schedule(
            CronField::Value(0),
            CronField::Step(6),
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let after = Utc.with_ymd_and_hms(2024, 1, 8, 10, 0, 0).unwrap();
        let next = next_run(&s, &after).unwrap();
        assert_eq!(next, Utc.with_ymd_and_hms(2024, 1, 8, 12, 0, 0).unwrap());
    }
}
