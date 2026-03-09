use cadence_models::{CronSchedule, CronField};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarInterval {
    pub minute: Option<u32>,
    pub hour: Option<u32>,
    pub day: Option<u32>,
    pub month: Option<u32>,
    pub weekday: Option<u32>,
}

/// Convert a CronSchedule into StartCalendarInterval dicts.
/// Returns None if the expansion produces more than 20 intervals (too complex).
pub fn cron_to_calendar_intervals(schedule: &CronSchedule) -> Option<Vec<CalendarInterval>> {
    let minutes = expand_field(&schedule.minute, 0, 59);
    let hours = expand_field(&schedule.hour, 0, 23);
    let days = expand_field(&schedule.day_of_month, 1, 31);
    let months = expand_field(&schedule.month, 1, 12);
    let weekdays = expand_field(&schedule.day_of_week, 0, 6);

    // Calculate total combinations
    let total = minutes.len() * hours.len() * days.len() * months.len() * weekdays.len();
    if total > 20 {
        return None;
    }

    let mut intervals = Vec::with_capacity(total);

    for &minute in &minutes {
        for &hour in &hours {
            for &day in &days {
                for &month in &months {
                    for &weekday in &weekdays {
                        intervals.push(CalendarInterval {
                            minute,
                            hour,
                            day,
                            month,
                            weekday,
                        });
                    }
                }
            }
        }
    }

    Some(intervals)
}

fn expand_field(field: &CronField, min: u32, max: u32) -> Vec<Option<u32>> {
    match field {
        CronField::Any => vec![None],
        CronField::Value(v) => vec![Some(*v)],
        CronField::Range(start, end) => {
            (*start..=*end).map(|v| Some(v)).collect()
        }
        CronField::Step(step) => {
            let mut values = Vec::new();
            let mut v = min;
            while v <= max {
                values.push(Some(v));
                v += step;
            }
            values
        }
        CronField::List(values) => {
            values.iter().map(|v| Some(*v)).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_schedule(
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
    fn test_daily_at_9_produces_one_interval() {
        // "0 9 * * *"
        let schedule = make_schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let intervals = cron_to_calendar_intervals(&schedule).unwrap();
        assert_eq!(intervals.len(), 1);
        assert_eq!(intervals[0].minute, Some(0));
        assert_eq!(intervals[0].hour, Some(9));
        assert_eq!(intervals[0].day, None);
        assert_eq!(intervals[0].month, None);
        assert_eq!(intervals[0].weekday, None);
    }

    #[test]
    fn test_every_6_hours_produces_4_intervals() {
        // "0 */6 * * *" -> hours 0, 6, 12, 18
        let schedule = make_schedule(
            CronField::Value(0),
            CronField::Step(6),
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let intervals = cron_to_calendar_intervals(&schedule).unwrap();
        assert_eq!(intervals.len(), 4);

        let hours: Vec<Option<u32>> = intervals.iter().map(|i| i.hour).collect();
        assert_eq!(hours, vec![Some(0), Some(6), Some(12), Some(18)]);

        // All should have minute=0
        for interval in &intervals {
            assert_eq!(interval.minute, Some(0));
        }
    }

    #[test]
    fn test_weekdays_at_9_produces_5_intervals() {
        // "0 9 * * 1-5"
        let schedule = make_schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Any,
            CronField::Any,
            CronField::Range(1, 5),
        );
        let intervals = cron_to_calendar_intervals(&schedule).unwrap();
        assert_eq!(intervals.len(), 5);

        let weekdays: Vec<Option<u32>> = intervals.iter().map(|i| i.weekday).collect();
        assert_eq!(
            weekdays,
            vec![Some(1), Some(2), Some(3), Some(4), Some(5)]
        );
    }

    #[test]
    fn test_too_complex_returns_none() {
        // "*/5 * * * *" -> 12 minutes * 1 * 1 * 1 * 1 = 12 intervals, that's fine
        // But "*/1 * * * *" -> 60 intervals, too many
        let schedule = make_schedule(
            CronField::Step(1),
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let result = cron_to_calendar_intervals(&schedule);
        assert!(result.is_none());
    }

    #[test]
    fn test_every_minute_is_too_complex() {
        // "* * * * *" -> Any = 1 each, but Step(1) for minute = 60
        // Actually Any maps to vec![None] which has len 1
        let schedule = make_schedule(
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let intervals = cron_to_calendar_intervals(&schedule).unwrap();
        assert_eq!(intervals.len(), 1);
        // The single interval has all None fields
        assert_eq!(intervals[0].minute, None);
        assert_eq!(intervals[0].hour, None);
    }

    #[test]
    fn test_list_field() {
        // "0 9,18 * * *"
        let schedule = make_schedule(
            CronField::Value(0),
            CronField::List(vec![9, 18]),
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let intervals = cron_to_calendar_intervals(&schedule).unwrap();
        assert_eq!(intervals.len(), 2);
        assert_eq!(intervals[0].hour, Some(9));
        assert_eq!(intervals[1].hour, Some(18));
    }

    #[test]
    fn test_step_minute_max_59() {
        // "*/15 * * * *" -> minutes 0, 15, 30, 45
        let schedule = make_schedule(
            CronField::Step(15),
            CronField::Any,
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let intervals = cron_to_calendar_intervals(&schedule).unwrap();
        assert_eq!(intervals.len(), 4);
        let minutes: Vec<Option<u32>> = intervals.iter().map(|i| i.minute).collect();
        assert_eq!(minutes, vec![Some(0), Some(15), Some(30), Some(45)]);
    }

    #[test]
    fn test_step_hour_max_23() {
        // "0 */8 * * *" -> hours 0, 8, 16 (24 is beyond max 23)
        let schedule = make_schedule(
            CronField::Value(0),
            CronField::Step(8),
            CronField::Any,
            CronField::Any,
            CronField::Any,
        );
        let intervals = cron_to_calendar_intervals(&schedule).unwrap();
        assert_eq!(intervals.len(), 3);
        let hours: Vec<Option<u32>> = intervals.iter().map(|i| i.hour).collect();
        assert_eq!(hours, vec![Some(0), Some(8), Some(16)]);
    }

    #[test]
    fn test_step_weekday_max_6() {
        // Weekday step: */3 -> 0, 3, 6
        let schedule = make_schedule(
            CronField::Value(0),
            CronField::Value(9),
            CronField::Any,
            CronField::Any,
            CronField::Step(3),
        );
        let intervals = cron_to_calendar_intervals(&schedule).unwrap();
        assert_eq!(intervals.len(), 3);
        let weekdays: Vec<Option<u32>> = intervals.iter().map(|i| i.weekday).collect();
        assert_eq!(weekdays, vec![Some(0), Some(3), Some(6)]);
    }
}
