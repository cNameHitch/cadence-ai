use std::path::Path;
use cadence_models::JobResult;
use crate::LogError;
use chrono::Utc;

/// Generate a timestamp string with millisecond precision for unique filenames.
fn timestamp_ms() -> String {
    Utc::now().format("%Y-%m-%dT%H-%M-%S-%3fZ").to_string()
}

/// Write stdout content to a timestamped log file
pub fn write_stdout(log_dir: &Path, job_id: &str, content: &str) -> Result<String, LogError> {
    let job_log_dir = log_dir.join(job_id);
    std::fs::create_dir_all(&job_log_dir)?;
    let filename = format!("{}.stdout.log", timestamp_ms());
    let path = job_log_dir.join(&filename);
    std::fs::write(&path, content)?;
    Ok(path.display().to_string())
}

/// Write stderr content to a timestamped log file
pub fn write_stderr(log_dir: &Path, job_id: &str, content: &str) -> Result<String, LogError> {
    let job_log_dir = log_dir.join(job_id);
    std::fs::create_dir_all(&job_log_dir)?;
    let filename = format!("{}.stderr.log", timestamp_ms());
    let path = job_log_dir.join(&filename);
    std::fs::write(&path, content)?;
    Ok(path.display().to_string())
}

/// Write a job result to YAML
pub fn write_result(log_dir: &Path, job_id: &str, result: &JobResult) -> Result<(), LogError> {
    let job_log_dir = log_dir.join(job_id);
    std::fs::create_dir_all(&job_log_dir)?;
    let filename = format!("{}.result.yaml", timestamp_ms());
    let path = job_log_dir.join(&filename);
    let yaml = serde_yaml::to_string(result)
        .map_err(|e| LogError::ParseError(e.to_string()))?;
    std::fs::write(&path, &yaml)?;

    // Also write last_result.yaml
    let last_path = job_log_dir.join("last_result.yaml");
    std::fs::write(&last_path, &yaml)?;

    Ok(())
}
