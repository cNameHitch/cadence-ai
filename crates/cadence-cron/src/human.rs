use cadence_models::{CronSchedule, CronField};

/// Generate a human-readable description of a cron schedule.
///
/// Examples:
/// - "0 9 * * *"     -> "Daily at 9:00"
/// - "0 9 * * 1-5"   -> "Weekdays at 9:00"
/// - "0 9 * * 1"     -> "Monday at 9:00"
/// - "*/15 * * * *"  -> "Every 15 minutes"
/// - "0 */6 * * *"   -> "Every 6 hours"
/// - "0 9 1 * *"     -> "1st of every month at 9:00"
/// - "30 14 * * 0,6" -> "Weekends at 14:30"
pub fn describe(schedule: &CronSchedule) -> String {
    // Pattern: Every minute (* * * * *)
    if is_any(&schedule.minute)
        && is_any(&schedule.hour)
        && is_any(&schedule.day_of_month)
        && is_any(&schedule.month)
        && is_any(&schedule.day_of_week)
    {
        return "Every minute".to_string();
    }

    // Pattern: Every N minutes (*/N with everything else Any)
    if let CronField::Step(n) = &schedule.minute {
        if is_any(&schedule.hour)
            && is_any(&schedule.day_of_month)
            && is_any(&schedule.month)
            && is_any(&schedule.day_of_week)
        {
            return format!("Every {} minutes", n);
        }
    }

    // Pattern: Every N hours (hour is Step, minute is specific value)
    if let CronField::Step(n) = &schedule.hour {
        if is_any(&schedule.day_of_month)
            && is_any(&schedule.month)
            && is_any(&schedule.day_of_week)
        {
            return format!("Every {} hours", n);
        }
    }

    // From here, we have a specific time (minute + hour)
    let time_str = format_time(&schedule.minute, &schedule.hour);

    // Pattern: Nth of every month at HH:MM
    if let CronField::Value(day) = &schedule.day_of_month {
        if is_any(&schedule.month) && is_any(&schedule.day_of_week) {
            return format!("{} of every month at {}", ordinal(*day), time_str);
        }
    }

    // Pattern: Weekdays/weekends/specific day at HH:MM
    match &schedule.day_of_week {
        CronField::Range(1, 5) => {
            return format!("Weekdays at {}", time_str);
        }
        CronField::Value(dow) => {
            return format!("{} at {}", day_name(*dow), time_str);
        }
        CronField::List(days) => {
            if is_weekends(days) {
                return format!("Weekends at {}", time_str);
            }
            let names: Vec<&str> = days.iter().map(|d| day_name(*d)).collect();
            return format!("{} at {}", names.join(", "), time_str);
        }
        CronField::Any => {
            // Daily
            return format!("Daily at {}", time_str);
        }
        CronField::Step(n) => {
            return format!("Every {} days at {}", n, time_str);
        }
        CronField::Range(start, end) => {
            return format!(
                "{}-{} at {}",
                day_name(*start),
                day_name(*end),
                time_str
            );
        }
    }
}

/// Generate a short label suitable for UI badges.
///
/// Examples:
/// - "Weekdays 9:00", "Every 6h", "Mon 9:00", "Daily 9:00", "Every 15m"
pub fn short_label(schedule: &CronSchedule) -> String {
    // Pattern: Every minute
    if is_any(&schedule.minute)
        && is_any(&schedule.hour)
        && is_any(&schedule.day_of_month)
        && is_any(&schedule.month)
        && is_any(&schedule.day_of_week)
    {
        return "Every 1m".to_string();
    }

    // Pattern: Every N minutes
    if let CronField::Step(n) = &schedule.minute {
        if is_any(&schedule.hour)
            && is_any(&schedule.day_of_month)
            && is_any(&schedule.month)
            && is_any(&schedule.day_of_week)
        {
            return format!("Every {}m", n);
        }
    }

    // Pattern: Every N hours
    if let CronField::Step(n) = &schedule.hour {
        if is_any(&schedule.day_of_month)
            && is_any(&schedule.month)
            && is_any(&schedule.day_of_week)
        {
            return format!("Every {}h", n);
        }
    }

    let time_str = format_time(&schedule.minute, &schedule.hour);

    // Pattern: Nth of every month
    if let CronField::Value(day) = &schedule.day_of_month {
        if is_any(&schedule.month) && is_any(&schedule.day_of_week) {
            return format!("{} {}", ordinal(*day), time_str);
        }
    }

    // Day-of-week patterns
    match &schedule.day_of_week {
        CronField::Range(1, 5) => {
            format!("Weekdays {}", time_str)
        }
        CronField::Value(dow) => {
            format!("{} {}", short_day_name(*dow), time_str)
        }
        CronField::List(days) => {
            if is_weekends(days) {
                format!("Weekends {}", time_str)
            } else {
                let names: Vec<&str> = days.iter().map(|d| short_day_name(*d)).collect();
                format!("{} {}", names.join(","), time_str)
            }
        }
        CronField::Any => {
            format!("Daily {}", time_str)
        }
        CronField::Step(n) => {
            format!("Every {}d {}", n, time_str)
        }
        CronField::Range(start, end) => {
            format!(
                "{}-{} {}",
                short_day_name(*start),
                short_day_name(*end),
                time_str
            )
        }
    }
}

fn is_any(field: &CronField) -> bool {
    matches!(field, CronField::Any)
}

/// Check if a list of days represents weekends (Saturday=6 and Sunday=0).
fn is_weekends(days: &[u32]) -> bool {
    if days.len() != 2 {
        return false;
    }
    let mut sorted = days.to_vec();
    sorted.sort();
    sorted == vec![0, 6]
}

/// Format time from minute and hour fields as "H:MM".
fn format_time(minute: &CronField, hour: &CronField) -> String {
    let min = match minute {
        CronField::Value(v) => *v,
        _ => 0,
    };
    let hr = match hour {
        CronField::Value(v) => *v,
        _ => 0,
    };
    format!("{}:{:02}", hr, min)
}

/// Convert day-of-week number (cron: 0=Sun..6=Sat) to full name.
fn day_name(dow: u32) -> &'static str {
    match dow {
        0 => "Sunday",
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        _ => "Unknown",
    }
}

/// Convert day-of-week number to short name.
fn short_day_name(dow: u32) -> &'static str {
    match dow {
        0 => "Sun",
        1 => "Mon",
        2 => "Tue",
        3 => "Wed",
        4 => "Thu",
        5 => "Fri",
        6 => "Sat",
        _ => "???",
    }
}

/// Convert a day number to ordinal string (1st, 2nd, 3rd, etc.).
fn ordinal(n: u32) -> String {
    let suffix = match n % 100 {
        11 | 12 | 13 => "th",
        _ => match n % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    format!("{}{}", n, suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sched(expr: &str) -> CronSchedule {
        crate::parse(expr).unwrap()
    }

    // ── describe tests ──

    #[test]
    fn test_describe_daily_at_9() {
        assert_eq!(describe(&sched("0 9 * * *")), "Daily at 9:00");
    }

    #[test]
    fn test_describe_weekdays_at_9() {
        assert_eq!(describe(&sched("0 9 * * 1-5")), "Weekdays at 9:00");
    }

    #[test]
    fn test_describe_monday_at_9() {
        assert_eq!(describe(&sched("0 9 * * 1")), "Monday at 9:00");
    }

    #[test]
    fn test_describe_every_15_minutes() {
        assert_eq!(describe(&sched("*/15 * * * *")), "Every 15 minutes");
    }

    #[test]
    fn test_describe_every_6_hours() {
        assert_eq!(describe(&sched("0 */6 * * *")), "Every 6 hours");
    }

    #[test]
    fn test_describe_first_of_month_at_9() {
        assert_eq!(describe(&sched("0 9 1 * *")), "1st of every month at 9:00");
    }

    #[test]
    fn test_describe_weekends_at_1430() {
        assert_eq!(describe(&sched("30 14 * * 0,6")), "Weekends at 14:30");
    }

    #[test]
    fn test_describe_every_minute() {
        assert_eq!(describe(&sched("* * * * *")), "Every minute");
    }

    #[test]
    fn test_describe_sunday_at_noon() {
        assert_eq!(describe(&sched("0 12 * * 0")), "Sunday at 12:00");
    }

    #[test]
    fn test_describe_every_2_hours() {
        assert_eq!(describe(&sched("0 */2 * * *")), "Every 2 hours");
    }

    #[test]
    fn test_describe_15th_of_month() {
        assert_eq!(describe(&sched("0 10 15 * *")), "15th of every month at 10:00");
    }

    #[test]
    fn test_describe_2nd_of_month() {
        assert_eq!(describe(&sched("0 8 2 * *")), "2nd of every month at 8:00");
    }

    #[test]
    fn test_describe_3rd_of_month() {
        assert_eq!(describe(&sched("0 8 3 * *")), "3rd of every month at 8:00");
    }

    #[test]
    fn test_describe_11th_of_month() {
        assert_eq!(describe(&sched("0 8 11 * *")), "11th of every month at 8:00");
    }

    #[test]
    fn test_describe_21st_of_month() {
        assert_eq!(describe(&sched("0 8 21 * *")), "21st of every month at 8:00");
    }

    // ── short_label tests ──

    #[test]
    fn test_short_label_weekdays_9() {
        assert_eq!(short_label(&sched("0 9 * * 1-5")), "Weekdays 9:00");
    }

    #[test]
    fn test_short_label_every_6h() {
        assert_eq!(short_label(&sched("0 */6 * * *")), "Every 6h");
    }

    #[test]
    fn test_short_label_mon_9() {
        assert_eq!(short_label(&sched("0 9 * * 1")), "Mon 9:00");
    }

    #[test]
    fn test_short_label_daily_9() {
        assert_eq!(short_label(&sched("0 9 * * *")), "Daily 9:00");
    }

    #[test]
    fn test_short_label_every_15m() {
        assert_eq!(short_label(&sched("*/15 * * * *")), "Every 15m");
    }

    #[test]
    fn test_short_label_weekends() {
        assert_eq!(short_label(&sched("30 14 * * 0,6")), "Weekends 14:30");
    }

    #[test]
    fn test_short_label_1st_of_month() {
        assert_eq!(short_label(&sched("0 9 1 * *")), "1st 9:00");
    }

    // ── ordinal tests ──

    #[test]
    fn test_ordinal() {
        assert_eq!(ordinal(1), "1st");
        assert_eq!(ordinal(2), "2nd");
        assert_eq!(ordinal(3), "3rd");
        assert_eq!(ordinal(4), "4th");
        assert_eq!(ordinal(11), "11th");
        assert_eq!(ordinal(12), "12th");
        assert_eq!(ordinal(13), "13th");
        assert_eq!(ordinal(21), "21st");
        assert_eq!(ordinal(22), "22nd");
        assert_eq!(ordinal(23), "23rd");
        assert_eq!(ordinal(31), "31st");
    }
}
