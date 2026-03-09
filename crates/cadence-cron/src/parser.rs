use cadence_models::{CronSchedule, CronField};
use crate::CronError;

/// Parse a 5-field cron expression string into a CronSchedule.
///
/// Supported syntax per field:
/// - `*` — any value
/// - `*/N` — every N (step)
/// - `N` — specific value
/// - `N-M` — range (inclusive), N must be <= M
/// - `N,M,O` — list of specific values
///
/// Fields: minute(0-59) hour(0-23) day_of_month(1-31) month(1-12) day_of_week(0-7, 7=0=Sunday)
pub fn parse(expr: &str) -> Result<CronSchedule, CronError> {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return Err(CronError::Empty);
    }

    let fields: Vec<&str> = trimmed.split_whitespace().collect();
    if fields.len() != 5 {
        return Err(CronError::WrongFieldCount {
            expr: trimmed.to_string(),
            count: fields.len(),
        });
    }

    let minute = parse_field(fields[0], "minute", 0, 59)?;
    let hour = parse_field(fields[1], "hour", 0, 23)?;
    let day_of_month = parse_field(fields[2], "day_of_month", 1, 31)?;
    let month = parse_field(fields[3], "month", 1, 12)?;
    let day_of_week = parse_dow_field(fields[4])?;

    Ok(CronSchedule {
        minute,
        hour,
        day_of_month,
        month,
        day_of_week,
        raw: trimmed.to_string(),
    })
}

/// Parse a single cron field with validation against min/max bounds.
fn parse_field(
    raw: &str,
    field_name: &'static str,
    min: u32,
    max: u32,
) -> Result<CronField, CronError> {
    // Wildcard
    if raw == "*" {
        return Ok(CronField::Any);
    }

    // Step: */N
    if let Some(step_str) = raw.strip_prefix("*/") {
        let step: u32 = step_str.parse().map_err(|_| CronError::ParseField {
            field: field_name,
            raw: raw.to_string(),
        })?;
        if step == 0 {
            return Err(CronError::ParseField {
                field: field_name,
                raw: raw.to_string(),
            });
        }
        // Step value itself doesn't need range validation — it's a divisor,
        // but we validate it's at least 1 (done above).
        return Ok(CronField::Step(step));
    }

    // List: N,M,O (check for comma before range)
    if raw.contains(',') {
        let parts: Vec<&str> = raw.split(',').collect();
        let mut values = Vec::with_capacity(parts.len());
        for part in &parts {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                return Err(CronError::ParseField {
                    field: field_name,
                    raw: raw.to_string(),
                });
            }
            let val: u32 = trimmed.parse().map_err(|_| CronError::ParseField {
                field: field_name,
                raw: raw.to_string(),
            })?;
            validate_range(val, field_name, min, max)?;
            values.push(val);
        }
        return Ok(CronField::List(values));
    }

    // Range: N-M
    if raw.contains('-') {
        let parts: Vec<&str> = raw.splitn(2, '-').collect();
        if parts.len() != 2 {
            return Err(CronError::ParseField {
                field: field_name,
                raw: raw.to_string(),
            });
        }
        let start: u32 = parts[0].parse().map_err(|_| CronError::ParseField {
            field: field_name,
            raw: raw.to_string(),
        })?;
        let end: u32 = parts[1].parse().map_err(|_| CronError::ParseField {
            field: field_name,
            raw: raw.to_string(),
        })?;
        if start > end {
            return Err(CronError::ParseField {
                field: field_name,
                raw: raw.to_string(),
            });
        }
        validate_range(start, field_name, min, max)?;
        validate_range(end, field_name, min, max)?;
        return Ok(CronField::Range(start, end));
    }

    // Single value: N
    let val: u32 = raw.parse().map_err(|_| CronError::ParseField {
        field: field_name,
        raw: raw.to_string(),
    })?;
    validate_range(val, field_name, min, max)?;
    Ok(CronField::Value(val))
}

/// Parse the day-of-week field with special handling for 7 → 0 normalization.
/// Day-of-week range: 0-7, where 7 is treated as Sunday (same as 0).
fn parse_dow_field(raw: &str) -> Result<CronField, CronError> {
    let field_name = "day_of_week";
    let min = 0u32;
    let max = 7u32;

    // Wildcard
    if raw == "*" {
        return Ok(CronField::Any);
    }

    // Step: */N
    if let Some(step_str) = raw.strip_prefix("*/") {
        let step: u32 = step_str.parse().map_err(|_| CronError::ParseField {
            field: field_name,
            raw: raw.to_string(),
        })?;
        if step == 0 {
            return Err(CronError::ParseField {
                field: field_name,
                raw: raw.to_string(),
            });
        }
        return Ok(CronField::Step(step));
    }

    // List: N,M,O
    if raw.contains(',') {
        let parts: Vec<&str> = raw.split(',').collect();
        let mut values = Vec::with_capacity(parts.len());
        for part in &parts {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                return Err(CronError::ParseField {
                    field: field_name,
                    raw: raw.to_string(),
                });
            }
            let val: u32 = trimmed.parse().map_err(|_| CronError::ParseField {
                field: field_name,
                raw: raw.to_string(),
            })?;
            validate_range(val, field_name, min, max)?;
            values.push(normalize_dow(val));
        }
        return Ok(CronField::List(values));
    }

    // Range: N-M
    if raw.contains('-') {
        let parts: Vec<&str> = raw.splitn(2, '-').collect();
        if parts.len() != 2 {
            return Err(CronError::ParseField {
                field: field_name,
                raw: raw.to_string(),
            });
        }
        let start: u32 = parts[0].parse().map_err(|_| CronError::ParseField {
            field: field_name,
            raw: raw.to_string(),
        })?;
        let end: u32 = parts[1].parse().map_err(|_| CronError::ParseField {
            field: field_name,
            raw: raw.to_string(),
        })?;
        if start > end {
            return Err(CronError::ParseField {
                field: field_name,
                raw: raw.to_string(),
            });
        }
        validate_range(start, field_name, min, max)?;
        validate_range(end, field_name, min, max)?;
        return Ok(CronField::Range(normalize_dow(start), normalize_dow(end)));
    }

    // Single value: N
    let val: u32 = raw.parse().map_err(|_| CronError::ParseField {
        field: field_name,
        raw: raw.to_string(),
    })?;
    validate_range(val, field_name, min, max)?;
    Ok(CronField::Value(normalize_dow(val)))
}

/// Normalize day-of-week: 7 becomes 0 (both represent Sunday).
fn normalize_dow(val: u32) -> u32 {
    if val == 7 { 0 } else { val }
}

/// Validate that a value falls within the allowed range for a field.
fn validate_range(
    value: u32,
    field: &'static str,
    min: u32,
    max: u32,
) -> Result<(), CronError> {
    if value < min || value > max {
        Err(CronError::OutOfRange { field, value, min, max })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Successful parsing ──

    #[test]
    fn test_parse_daily_at_9() {
        let s = parse("0 9 * * *").unwrap();
        assert_eq!(s.minute, CronField::Value(0));
        assert_eq!(s.hour, CronField::Value(9));
        assert_eq!(s.day_of_month, CronField::Any);
        assert_eq!(s.month, CronField::Any);
        assert_eq!(s.day_of_week, CronField::Any);
        assert_eq!(s.raw, "0 9 * * *");
    }

    #[test]
    fn test_parse_weekdays_at_9() {
        let s = parse("0 9 * * 1-5").unwrap();
        assert_eq!(s.minute, CronField::Value(0));
        assert_eq!(s.hour, CronField::Value(9));
        assert_eq!(s.day_of_month, CronField::Any);
        assert_eq!(s.month, CronField::Any);
        assert_eq!(s.day_of_week, CronField::Range(1, 5));
        assert_eq!(s.raw, "0 9 * * 1-5");
    }

    #[test]
    fn test_parse_every_15_minutes() {
        let s = parse("*/15 * * * *").unwrap();
        assert_eq!(s.minute, CronField::Step(15));
        assert_eq!(s.hour, CronField::Any);
        assert_eq!(s.day_of_month, CronField::Any);
        assert_eq!(s.month, CronField::Any);
        assert_eq!(s.day_of_week, CronField::Any);
    }

    #[test]
    fn test_parse_every_6_hours() {
        let s = parse("0 */6 * * *").unwrap();
        assert_eq!(s.minute, CronField::Value(0));
        assert_eq!(s.hour, CronField::Step(6));
    }

    #[test]
    fn test_parse_monday_at_9() {
        let s = parse("0 9 * * 1").unwrap();
        assert_eq!(s.day_of_week, CronField::Value(1));
    }

    #[test]
    fn test_parse_first_of_month_at_9() {
        let s = parse("0 9 1 * *").unwrap();
        assert_eq!(s.day_of_month, CronField::Value(1));
    }

    #[test]
    fn test_parse_weekends() {
        let s = parse("30 14 * * 0,6").unwrap();
        assert_eq!(s.minute, CronField::Value(30));
        assert_eq!(s.hour, CronField::Value(14));
        assert_eq!(s.day_of_week, CronField::List(vec![0, 6]));
    }

    #[test]
    fn test_parse_list_hours() {
        let s = parse("0 9,12,18 * * *").unwrap();
        assert_eq!(s.minute, CronField::Value(0));
        assert_eq!(s.hour, CronField::List(vec![9, 12, 18]));
    }

    #[test]
    fn test_parse_every_minute() {
        let s = parse("* * * * *").unwrap();
        assert_eq!(s.minute, CronField::Any);
        assert_eq!(s.hour, CronField::Any);
        assert_eq!(s.day_of_month, CronField::Any);
        assert_eq!(s.month, CronField::Any);
        assert_eq!(s.day_of_week, CronField::Any);
    }

    #[test]
    fn test_parse_step_7() {
        let s = parse("*/7 * * * *").unwrap();
        assert_eq!(s.minute, CronField::Step(7));
    }

    // ── Day-of-week 7 normalization ──

    #[test]
    fn test_dow_7_normalizes_to_0_value() {
        let s = parse("0 9 * * 7").unwrap();
        assert_eq!(s.day_of_week, CronField::Value(0));
    }

    #[test]
    fn test_dow_7_normalizes_to_0_in_list() {
        let s = parse("0 9 * * 7,6").unwrap();
        assert_eq!(s.day_of_week, CronField::List(vec![0, 6]));
    }

    // ── Parse errors ──

    #[test]
    fn test_parse_empty() {
        let err = parse("").unwrap_err();
        assert!(matches!(err, CronError::Empty));
    }

    #[test]
    fn test_parse_whitespace_only() {
        let err = parse("   ").unwrap_err();
        assert!(matches!(err, CronError::Empty));
    }

    #[test]
    fn test_parse_four_fields() {
        let err = parse("0 9 * *").unwrap_err();
        match err {
            CronError::WrongFieldCount { count, .. } => assert_eq!(count, 4),
            _ => panic!("Expected WrongFieldCount"),
        }
    }

    #[test]
    fn test_parse_six_fields() {
        let err = parse("* * * * * *").unwrap_err();
        match err {
            CronError::WrongFieldCount { count, .. } => assert_eq!(count, 6),
            _ => panic!("Expected WrongFieldCount"),
        }
    }

    #[test]
    fn test_parse_hour_out_of_range() {
        let err = parse("0 25 * * *").unwrap_err();
        match err {
            CronError::OutOfRange { field, value, .. } => {
                assert_eq!(field, "hour");
                assert_eq!(value, 25);
            }
            _ => panic!("Expected OutOfRange, got {:?}", err),
        }
    }

    #[test]
    fn test_parse_minute_out_of_range() {
        let err = parse("60 9 * * *").unwrap_err();
        match err {
            CronError::OutOfRange { field, value, .. } => {
                assert_eq!(field, "minute");
                assert_eq!(value, 60);
            }
            _ => panic!("Expected OutOfRange, got {:?}", err),
        }
    }

    #[test]
    fn test_parse_dow_out_of_range() {
        let err = parse("0 9 * * 8").unwrap_err();
        match err {
            CronError::OutOfRange { field, value, .. } => {
                assert_eq!(field, "day_of_week");
                assert_eq!(value, 8);
            }
            _ => panic!("Expected OutOfRange, got {:?}", err),
        }
    }

    #[test]
    fn test_parse_reversed_range() {
        let err = parse("0 9 * * 5-1").unwrap_err();
        assert!(matches!(err, CronError::ParseField { .. }));
    }

    #[test]
    fn test_parse_month_out_of_range_zero() {
        let err = parse("0 9 * 0 *").unwrap_err();
        match err {
            CronError::OutOfRange { field, value, min, max } => {
                assert_eq!(field, "month");
                assert_eq!(value, 0);
                assert_eq!(min, 1);
                assert_eq!(max, 12);
            }
            _ => panic!("Expected OutOfRange, got {:?}", err),
        }
    }

    #[test]
    fn test_parse_month_out_of_range_13() {
        let err = parse("0 9 * 13 *").unwrap_err();
        match err {
            CronError::OutOfRange { field, value, .. } => {
                assert_eq!(field, "month");
                assert_eq!(value, 13);
            }
            _ => panic!("Expected OutOfRange, got {:?}", err),
        }
    }

    #[test]
    fn test_parse_dom_out_of_range_zero() {
        let err = parse("0 9 0 * *").unwrap_err();
        match err {
            CronError::OutOfRange { field, value, .. } => {
                assert_eq!(field, "day_of_month");
                assert_eq!(value, 0);
            }
            _ => panic!("Expected OutOfRange, got {:?}", err),
        }
    }

    #[test]
    fn test_parse_dom_out_of_range_32() {
        let err = parse("0 9 32 * *").unwrap_err();
        match err {
            CronError::OutOfRange { field, value, .. } => {
                assert_eq!(field, "day_of_month");
                assert_eq!(value, 32);
            }
            _ => panic!("Expected OutOfRange, got {:?}", err),
        }
    }

    #[test]
    fn test_parse_invalid_text() {
        let err = parse("abc def ghi jkl mno").unwrap_err();
        assert!(matches!(err, CronError::ParseField { .. }));
    }

    #[test]
    fn test_parse_preserves_raw() {
        let s = parse("0 9 * * 1-5").unwrap();
        assert_eq!(s.raw, "0 9 * * 1-5");
    }

    #[test]
    fn test_parse_trims_whitespace() {
        let s = parse("  0 9 * * *  ").unwrap();
        assert_eq!(s.raw, "0 9 * * *");
        assert_eq!(s.minute, CronField::Value(0));
    }

    #[test]
    fn test_parse_step_zero_rejected() {
        let err = parse("*/0 * * * *").unwrap_err();
        assert!(matches!(err, CronError::ParseField { .. }));
    }

    #[test]
    fn test_parse_empty_list_value() {
        // "0," has an empty segment after the comma
        let err = parse("0, 9 * * *").unwrap_err();
        // This is tricky: "0," is actually part of the first field
        // since split_whitespace would give "0," as one token
        assert!(matches!(err, CronError::ParseField { .. }));
    }
}
