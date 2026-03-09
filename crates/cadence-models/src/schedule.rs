use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronSchedule {
    pub minute: CronField,
    pub hour: CronField,
    pub day_of_month: CronField,
    pub month: CronField,
    pub day_of_week: CronField,
    pub raw: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CronField {
    Any,
    Value(u32),
    Range(u32, u32),
    Step(u32),
    List(Vec<u32>),
}

impl CronField {
    /// Check if a value matches this field
    pub fn matches(&self, value: u32) -> bool {
        match self {
            CronField::Any => true,
            CronField::Value(v) => *v == value,
            CronField::Range(start, end) => value >= *start && value <= *end,
            CronField::Step(step) => *step > 0 && value % step == 0,
            CronField::List(values) => values.contains(&value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cron_field_any_matches_everything() {
        assert!(CronField::Any.matches(0));
        assert!(CronField::Any.matches(59));
        assert!(CronField::Any.matches(100));
    }

    #[test]
    fn test_cron_field_value_exact_match() {
        let field = CronField::Value(5);
        assert!(field.matches(5));
        assert!(!field.matches(4));
        assert!(!field.matches(6));
        assert!(!field.matches(0));
    }

    #[test]
    fn test_cron_field_range_inclusive() {
        let field = CronField::Range(3, 7);
        assert!(!field.matches(2));
        assert!(field.matches(3));
        assert!(field.matches(5));
        assert!(field.matches(7));
        assert!(!field.matches(8));
    }

    #[test]
    fn test_cron_field_range_single_value() {
        let field = CronField::Range(5, 5);
        assert!(field.matches(5));
        assert!(!field.matches(4));
        assert!(!field.matches(6));
    }

    #[test]
    fn test_cron_field_step() {
        let field = CronField::Step(5);
        assert!(field.matches(0));
        assert!(field.matches(5));
        assert!(field.matches(10));
        assert!(field.matches(15));
        assert!(!field.matches(1));
        assert!(!field.matches(3));
        assert!(!field.matches(7));
    }

    #[test]
    fn test_cron_field_step_zero_never_matches() {
        let field = CronField::Step(0);
        assert!(!field.matches(0));
        assert!(!field.matches(1));
    }

    #[test]
    fn test_cron_field_step_one_matches_everything() {
        let field = CronField::Step(1);
        assert!(field.matches(0));
        assert!(field.matches(1));
        assert!(field.matches(59));
    }

    #[test]
    fn test_cron_field_list() {
        let field = CronField::List(vec![1, 5, 10, 15]);
        assert!(field.matches(1));
        assert!(field.matches(5));
        assert!(field.matches(10));
        assert!(field.matches(15));
        assert!(!field.matches(0));
        assert!(!field.matches(2));
        assert!(!field.matches(20));
    }

    #[test]
    fn test_cron_field_list_empty() {
        let field = CronField::List(vec![]);
        assert!(!field.matches(0));
        assert!(!field.matches(1));
    }

    #[test]
    fn test_cron_field_serde_roundtrip() {
        let fields = vec![
            CronField::Any,
            CronField::Value(42),
            CronField::Range(1, 10),
            CronField::Step(5),
            CronField::List(vec![1, 3, 5]),
        ];
        for field in fields {
            let json = serde_json::to_string(&field).unwrap();
            let deserialized: CronField = serde_json::from_str(&json).unwrap();
            assert_eq!(field, deserialized);
        }
    }

    #[test]
    fn test_cron_schedule_construction() {
        let schedule = CronSchedule {
            minute: CronField::Step(5),
            hour: CronField::Any,
            day_of_month: CronField::Any,
            month: CronField::Any,
            day_of_week: CronField::Any,
            raw: "*/5 * * * *".to_string(),
        };
        assert_eq!(schedule.raw, "*/5 * * * *");
        assert!(schedule.minute.matches(0));
        assert!(schedule.minute.matches(5));
        assert!(!schedule.minute.matches(3));
        assert!(schedule.hour.matches(12));
    }

    #[test]
    fn test_cron_schedule_specific_time() {
        let schedule = CronSchedule {
            minute: CronField::Value(30),
            hour: CronField::Value(9),
            day_of_month: CronField::Any,
            month: CronField::Any,
            day_of_week: CronField::Range(1, 5),
            raw: "30 9 * * 1-5".to_string(),
        };
        assert!(schedule.minute.matches(30));
        assert!(!schedule.minute.matches(31));
        assert!(schedule.hour.matches(9));
        assert!(!schedule.hour.matches(10));
        assert!(schedule.day_of_week.matches(1));
        assert!(schedule.day_of_week.matches(3));
        assert!(schedule.day_of_week.matches(5));
        assert!(!schedule.day_of_week.matches(0)); // Sunday
        assert!(!schedule.day_of_week.matches(6)); // Saturday
    }
}
