use std::path::Path;
use chrono::{DateTime, Utc};
use cadence_models::{JobResult, JobStatus};
use crate::LogError;

pub fn job_history(log_dir: &Path, job_id: &str, limit: usize) -> Result<Vec<JobResult>, LogError> {
    let job_log_dir = log_dir.join(job_id);
    if !job_log_dir.exists() {
        return Ok(vec![]);
    }

    let mut results = Vec::new();
    let entries = std::fs::read_dir(&job_log_dir)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.file_name()
            .map(|n| {
                let name = n.to_string_lossy();
                name.ends_with(".result.yaml") && name != "last_result.yaml"
            })
            .unwrap_or(false)
        {
            let contents = std::fs::read_to_string(&path)?;
            match serde_yaml::from_str::<JobResult>(&contents) {
                Ok(result) => results.push(result),
                Err(e) => {
                    tracing::warn!("Failed to parse result file {}: {}", path.display(), e);
                }
            }
        }
    }

    // Sort by started_at descending
    results.sort_by(|a, b| b.started_at.cmp(&a.started_at));
    results.truncate(limit);
    Ok(results)
}

pub fn project_history(
    log_dir: &Path,
    limit: usize,
    since: Option<DateTime<Utc>>,
    status_filter: Option<JobStatus>,
) -> Result<Vec<JobResult>, LogError> {
    if !log_dir.exists() {
        return Ok(vec![]);
    }

    let mut all_results = Vec::new();
    let entries = std::fs::read_dir(log_dir)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if let Some(job_id) = path.file_name().and_then(|n| n.to_str()) {
                let mut job_results = job_history(log_dir, job_id, limit)?;
                all_results.append(&mut job_results);
            }
        }
    }

    // Apply filters
    if let Some(since) = since {
        all_results.retain(|r| r.started_at >= since);
    }
    if let Some(status) = status_filter {
        all_results.retain(|r| r.status == status);
    }

    // Sort by started_at descending and truncate
    all_results.sort_by(|a, b| b.started_at.cmp(&a.started_at));
    all_results.truncate(limit);
    Ok(all_results)
}

pub fn tail_log(log_dir: &Path, job_id: &str, lines: usize) -> Result<Vec<String>, LogError> {
    let job_log_dir = log_dir.join(job_id);
    if !job_log_dir.exists() {
        return Ok(vec![]);
    }

    // Find the most recent stdout log
    let mut log_files: Vec<_> = std::fs::read_dir(&job_log_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path().file_name()
                .map(|n| n.to_string_lossy().ends_with(".stdout.log"))
                .unwrap_or(false)
        })
        .collect();

    log_files.sort_by_key(|e| e.file_name());

    if let Some(latest) = log_files.last() {
        let contents = std::fs::read_to_string(latest.path())?;
        let all_lines: Vec<String> = contents.lines().map(|l| l.to_string()).collect();
        let start = all_lines.len().saturating_sub(lines);
        Ok(all_lines[start..].to_vec())
    } else {
        Ok(vec![])
    }
}
