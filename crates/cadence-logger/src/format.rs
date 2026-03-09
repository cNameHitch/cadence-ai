use cadence_models::JobResult;

pub fn format_result_human(result: &JobResult) -> String {
    let status_icon = match result.status {
        cadence_models::JobStatus::Success => "\u{2713}",
        cadence_models::JobStatus::Failed => "\u{2717}",
        cadence_models::JobStatus::Running => "\u{25b6}",
        cadence_models::JobStatus::TimedOut => "\u{23f1}",
        cadence_models::JobStatus::Skipped => "\u{2298}",
    };

    let duration = result.duration_ms
        .map(|ms| {
            if ms < 1000 { format!("{}ms", ms) }
            else if ms < 60000 { format!("{:.1}s", ms as f64 / 1000.0) }
            else { format!("{:.1}m", ms as f64 / 60000.0) }
        })
        .unwrap_or_else(|| "\u{2014}".to_string());

    format!(
        "{} {} [{}] {} (attempt {})",
        status_icon,
        result.job_id,
        result.status,
        duration,
        result.attempt,
    )
}

pub fn format_result_json(result: &JobResult) -> String {
    serde_json::to_string_pretty(result).unwrap_or_else(|_| "{}".to_string())
}
