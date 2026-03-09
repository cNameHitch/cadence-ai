use chrono::{DateTime, Utc, Datelike, Timelike};
use cadence_models::CronSchedule;

/// Check if a given datetime matches a cron schedule.
///
/// All five fields (minute, hour, day_of_month, month, day_of_week) must match
/// for the datetime to be considered a match.
///
/// Day-of-week conversion: chrono uses Mon=1..Sun=7, cron uses Sun=0..Sat=6.
/// We convert chrono's representation to cron's before matching.
pub fn matches(schedule: &CronSchedule, dt: &DateTime<Utc>) -> bool {
    let minute = dt.minute();
    let hour = dt.hour();
    let day_of_month = dt.day();
    let month = dt.month();

    // Convert chrono day-of-week (Mon=1..Sun=7) to cron (Sun=0..Sat=6)
    let chrono_dow = dt.weekday().num_days_from_sunday(); // Sun=0, Mon=1, ..., Sat=6

    schedule.minute.matches(minute)
        && schedule.hour.matches(hour)
        && schedule.day_of_month.matches(day_of_month)
        && schedule.month.matches(month)
        && schedule.day_of_week.matches(chrono_dow)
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
    fn test_matches_daily_at_9() {
        // "0 9 * * *" — should match any day at 9:00
        let s = schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        // Monday 2024-01-08 09:00 UTC
        let dt = Utc.with_ymd_and_hms(2024, 1, 8, 9, 0, 0).unwrap();
        assert!(matches(&s, &dt));

        // Same day at 10:00 — should not match
        let dt2 = Utc.with_ymd_and_hms(2024, 1, 8, 10, 0, 0).unwrap();
        assert!(!matches(&s, &dt2));
    }

    #[test]
    fn test_matches_weekdays_at_9() {
        // "0 9 * * 1-5"
        let s = schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Any,
            CronField::Any,
            CronField::Range(1, 5),
        );

        // Monday 2024-01-08 09:00 UTC
        let monday = Utc.with_ymd_and_hms(2024, 1, 8, 9, 0, 0).unwrap();
        assert!(matches(&s, &monday));

        // Friday 2024-01-12 09:00 UTC
        let friday = Utc.with_ymd_and_hms(2024, 1, 12, 9, 0, 0).unwrap();
        assert!(matches(&s, &friday));

        // Saturday 2024-01-13 09:00 UTC
        let saturday = Utc.with_ymd_and_hms(2024, 1, 13, 9, 0, 0).unwrap();
        assert!(!matches(&s, &saturday));

        // Sunday 2024-01-14 09:00 UTC
        let sunday = Utc.with_ymd_and_hms(2024, 1, 14, 9, 0, 0).unwrap();
        assert!(!matches(&s, &sunday));
    }

    #[test]
    fn test_matches_every_15_minutes() {
        // "*/15 * * * *"
        let s = schedule(
            CronField::Step(15),
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );

        let dt_00 = Utc.with_ymd_and_hms(2024, 1, 8, 10, 0, 0).unwrap();
        let dt_15 = Utc.with_ymd_and_hms(2024, 1, 8, 10, 15, 0).unwrap();
        let dt_30 = Utc.with_ymd_and_hms(2024, 1, 8, 10, 30, 0).unwrap();
        let dt_45 = Utc.with_ymd_and_hms(2024, 1, 8, 10, 45, 0).unwrap();
        let dt_07 = Utc.with_ymd_and_hms(2024, 1, 8, 10, 7, 0).unwrap();

        assert!(matches(&s, &dt_00));
        assert!(matches(&s, &dt_15));
        assert!(matches(&s, &dt_30));
        assert!(matches(&s, &dt_45));
        assert!(!matches(&s, &dt_07));
    }

    #[test]
    fn test_matches_weekends() {
        // "30 14 * * 0,6"
        let s = schedule(
            CronField::Value(30),
            CronField::Value(14),
            CronField::Any,
            CronField::Any,
            CronField::List(vec![0, 6]),
        );

        // Saturday 2024-01-13 14:30 UTC
        let saturday = Utc.with_ymd_and_hms(2024, 1, 13, 14, 30, 0).unwrap();
        assert!(matches(&s, &saturday));

        // Sunday 2024-01-14 14:30 UTC
        let sunday = Utc.with_ymd_and_hms(2024, 1, 14, 14, 30, 0).unwrap();
        assert!(matches(&s, &sunday));

        // Monday 2024-01-15 14:30 UTC
        let monday = Utc.with_ymd_and_hms(2024, 1, 15, 14, 30, 0).unwrap();
        assert!(!matches(&s, &monday));
    }

    #[test]
    fn test_matches_first_of_month() {
        // "0 9 1 * *"
        let s = schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Value(1),
            CronField::Any,
            CronField::Any,
        );

        let first = Utc.with_ymd_and_hms(2024, 2, 1, 9, 0, 0).unwrap();
        assert!(matches(&s, &first));

        let second = Utc.with_ymd_and_hms(2024, 2, 2, 9, 0, 0).unwrap();
        assert!(!matches(&s, &second));
    }

    #[test]
    fn test_matches_specific_month() {
        // "0 9 * 3 *" — March only
        let s = schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Any,
            CronField::Value(3),
            CronField::Any,
        );

        let march = Utc.with_ymd_and_hms(2024, 3, 1, 9, 0, 0).unwrap();
        assert!(matches(&s, &march));

        let feb = Utc.with_ymd_and_hms(2024, 2, 1, 9, 0, 0).unwrap();
        assert!(!matches(&s, &feb));
    }

    #[test]
    fn test_matches_every_minute() {
        // "* * * * *"
        let s = schedule(
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );

        let dt = Utc.with_ymd_and_hms(2024, 6, 15, 13, 37, 0).unwrap();
        assert!(matches(&s, &dt));
    }

    #[test]
    fn test_matches_step_7_minutes() {
        // "*/7 * * * *" — matches at 0, 7, 14, 21, 28, 35, 42, 49, 56
        let s = schedule(
            CronField::Step(7),
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );

        let dt_0 = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        let dt_7 = Utc.with_ymd_and_hms(2024, 1, 1, 0, 7, 0).unwrap();
        let dt_14 = Utc.with_ymd_and_hms(2024, 1, 1, 0, 14, 0).unwrap();
        let dt_5 = Utc.with_ymd_and_hms(2024, 1, 1, 0, 5, 0).unwrap();
        let dt_56 = Utc.with_ymd_and_hms(2024, 1, 1, 0, 56, 0).unwrap();

        assert!(matches(&s, &dt_0));
        assert!(matches(&s, &dt_7));
        assert!(matches(&s, &dt_14));
        assert!(!matches(&s, &dt_5));
        assert!(matches(&s, &dt_56));
    }

    #[test]
    fn test_matches_monday_at_9() {
        // "0 9 * * 1"
        let s = schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Any,
            CronField::Any,
            CronField::Value(1),
        );

        // Monday 2024-01-08 09:00 UTC
        let monday = Utc.with_ymd_and_hms(2024, 1, 8, 9, 0, 0).unwrap();
        assert!(matches(&s, &monday));

        // Tuesday 2024-01-09 09:00 UTC
        let tuesday = Utc.with_ymd_and_hms(2024, 1, 9, 9, 0, 0).unwrap();
        assert!(!matches(&s, &tuesday));
    }

    #[test]
    fn test_matches_hour_list() {
        // "0 9,12,18 * * *"
        let s = schedule(
            CronField::Value(0),
            CronField::List(vec![9, 12, 18]),
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );

        let at_9 = Utc.with_ymd_and_hms(2024, 1, 8, 9, 0, 0).unwrap();
        let at_12 = Utc.with_ymd_and_hms(2024, 1, 8, 12, 0, 0).unwrap();
        let at_18 = Utc.with_ymd_and_hms(2024, 1, 8, 18, 0, 0).unwrap();
        let at_10 = Utc.with_ymd_and_hms(2024, 1, 8, 10, 0, 0).unwrap();

        assert!(matches(&s, &at_9));
        assert!(matches(&s, &at_12));
        assert!(matches(&s, &at_18));
        assert!(!matches(&s, &at_10));
    }
}
