pub mod file;
pub mod rotation;
pub mod query;
pub mod format;

use std::path::Path;
use chrono::{DateTime, Utc};
use cadence_models::{JobResult, JobStatus};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LogError {
    #[error("Failed to read log: {0}")]
    ReadError(#[from] std::io::Error),
    #[error("Failed to parse log entry: {0}")]
    ParseError(String),
    #[error("Log directory not found: {path}")]
    DirNotFound { path: String },
}

/// Initialize the logging system for the runner.
pub fn init_runner_logging(
    log_dir: &Path,
    job_id: &str,
    verbose: bool,
) -> Result<(), LogError> {
    use tracing_subscriber::EnvFilter;

    let job_log_dir = log_dir.join(job_id);
    std::fs::create_dir_all(&job_log_dir)?;

    let filter = if verbose {
        EnvFilter::new("debug")
    } else {
        EnvFilter::new("info")
    };

    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_thread_ids(false)
        .finish();

    // Only set if not already set (for tests)
    let _ = tracing::subscriber::set_global_default(subscriber);

    Ok(())
}

/// Write a job execution result to the log directory.
pub fn write_job_result(
    log_dir: &Path,
    job_id: &str,
    result: &JobResult,
) -> Result<(), LogError> {
    file::write_result(log_dir, job_id, result)
}

/// Query execution history for a job.
pub fn query_job_history(
    log_dir: &Path,
    job_id: &str,
    limit: usize,
) -> Result<Vec<JobResult>, LogError> {
    query::job_history(log_dir, job_id, limit)
}

/// Query execution history across all jobs in a project.
pub fn query_project_history(
    log_dir: &Path,
    limit: usize,
    since: Option<DateTime<Utc>>,
    status_filter: Option<JobStatus>,
) -> Result<Vec<JobResult>, LogError> {
    query::project_history(log_dir, limit, since, status_filter)
}

/// Enforce log retention policy. Returns bytes freed.
pub fn enforce_retention(
    log_dir: &Path,
    retention_days: u32,
) -> Result<u64, LogError> {
    rotation::enforce_retention(log_dir, retention_days)
}

/// Tail a job's log file (last N lines).
pub fn tail_log(
    log_dir: &Path,
    job_id: &str,
    lines: usize,
) -> Result<Vec<String>, LogError> {
    query::tail_log(log_dir, job_id, lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn make_result(job_id: &str, status: JobStatus, duration_ms: Option<u64>, attempt: u32) -> JobResult {
        JobResult {
            job_id: job_id.to_string(),
            project_id: "test-project".to_string(),
            status,
            started_at: Utc::now(),
            finished_at: Some(Utc::now()),
            duration_ms,
            exit_code: Some(0),
            stdout_path: None,
            stderr_path: None,
            result_path: None,
            error_message: None,
            attempt,
        }
    }

    #[test]
    fn test_write_result_and_read_back_via_query() {
        let tmp = TempDir::new().unwrap();
        let log_dir = tmp.path();
        let job_id = "job-abc";

        let result = make_result(job_id, JobStatus::Success, Some(1500), 1);
        write_job_result(log_dir, job_id, &result).unwrap();

        let history = query_job_history(log_dir, job_id, 10).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].job_id, job_id);
        assert_eq!(history[0].status, JobStatus::Success);
        assert_eq!(history[0].duration_ms, Some(1500));
        assert_eq!(history[0].attempt, 1);
    }

    #[test]
    fn test_write_multiple_results_and_query_with_limit() {
        let tmp = TempDir::new().unwrap();
        let log_dir = tmp.path();
        let job_id = "job-multi";

        for i in 0..5 {
            let result = make_result(job_id, JobStatus::Success, Some(i * 100), i as u32);
            // Sleep to ensure millisecond-precision timestamps differ
            std::thread::sleep(std::time::Duration::from_millis(5));
            write_job_result(log_dir, job_id, &result).unwrap();
        }

        let history = query_job_history(log_dir, job_id, 3).unwrap();
        assert_eq!(history.len(), 3);
    }

    #[test]
    fn test_query_nonexistent_job_returns_empty() {
        let tmp = TempDir::new().unwrap();
        let history = query_job_history(tmp.path(), "no-such-job", 10).unwrap();
        assert!(history.is_empty());
    }

    #[test]
    fn test_tail_log_returns_correct_lines() {
        let tmp = TempDir::new().unwrap();
        let log_dir = tmp.path();
        let job_id = "job-tail";

        let content = (1..=20).map(|i| format!("line {}", i)).collect::<Vec<_>>().join("\n");
        file::write_stdout(log_dir, job_id, &content).unwrap();

        let lines = tail_log(log_dir, job_id, 5).unwrap();
        assert_eq!(lines.len(), 5);
        assert_eq!(lines[0], "line 16");
        assert_eq!(lines[4], "line 20");
    }

    #[test]
    fn test_tail_log_fewer_lines_than_requested() {
        let tmp = TempDir::new().unwrap();
        let log_dir = tmp.path();
        let job_id = "job-short";

        file::write_stdout(log_dir, job_id, "only one line").unwrap();

        let lines = tail_log(log_dir, job_id, 10).unwrap();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0], "only one line");
    }

    #[test]
    fn test_tail_log_nonexistent_job_returns_empty() {
        let tmp = TempDir::new().unwrap();
        let lines = tail_log(tmp.path(), "ghost", 5).unwrap();
        assert!(lines.is_empty());
    }

    #[test]
    fn test_enforce_retention_removes_old_files() {
        let tmp = TempDir::new().unwrap();
        let log_dir = tmp.path();
        let job_id = "job-old";

        // Write a result file
        let result = make_result(job_id, JobStatus::Success, Some(100), 1);
        write_job_result(log_dir, job_id, &result).unwrap();

        // Write a stdout file
        file::write_stdout(log_dir, job_id, "old output").unwrap();

        let job_log_dir = log_dir.join(job_id);

        // Manually backdate the non-last_result files
        let old_time = std::time::SystemTime::now() - std::time::Duration::from_secs(60 * 60 * 24 * 40);
        for entry in std::fs::read_dir(&job_log_dir).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().to_string();
            if name != "last_result.yaml" {
                // Set modification time to 40 days ago
                let f = std::fs::File::open(entry.path()).unwrap();
                f.set_modified(old_time).unwrap();
            }
        }

        // Enforce 30-day retention
        let freed = enforce_retention(log_dir, 30).unwrap();
        assert!(freed > 0, "Should have freed some bytes");

        // last_result.yaml should still exist
        assert!(job_log_dir.join("last_result.yaml").exists());

        // Other files should be gone
        let remaining: Vec<_> = std::fs::read_dir(&job_log_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(remaining, vec!["last_result.yaml"]);
    }

    #[test]
    fn test_enforce_retention_on_nonexistent_dir() {
        let freed = enforce_retention(Path::new("/tmp/no-such-dir-cadence-test"), 30).unwrap();
        assert_eq!(freed, 0);
    }

    #[test]
    fn test_format_result_human_success() {
        let result = make_result("my-job", JobStatus::Success, Some(1500), 1);
        let formatted = format::format_result_human(&result);
        assert!(formatted.contains("my-job"));
        assert!(formatted.contains("success"));
        assert!(formatted.contains("1.5s"));
        assert!(formatted.contains("attempt 1"));
    }

    #[test]
    fn test_format_result_human_failed_ms() {
        let result = make_result("fail-job", JobStatus::Failed, Some(500), 2);
        let formatted = format::format_result_human(&result);
        assert!(formatted.contains("fail-job"));
        assert!(formatted.contains("failed"));
        assert!(formatted.contains("500ms"));
        assert!(formatted.contains("attempt 2"));
    }

    #[test]
    fn test_format_result_human_minutes() {
        let result = make_result("long-job", JobStatus::Success, Some(120000), 1);
        let formatted = format::format_result_human(&result);
        assert!(formatted.contains("2.0m"));
    }

    #[test]
    fn test_format_result_human_no_duration() {
        let result = make_result("no-dur", JobStatus::Running, None, 1);
        let formatted = format::format_result_human(&result);
        assert!(formatted.contains("\u{2014}")); // em dash
    }

    #[test]
    fn test_format_result_json() {
        let result = make_result("json-job", JobStatus::Success, Some(100), 1);
        let json_str = format::format_result_json(&result);
        let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(parsed["job_id"], "json-job");
        assert_eq!(parsed["status"], "success");
    }

    #[test]
    fn test_project_history_with_status_filter() {
        let tmp = TempDir::new().unwrap();
        let log_dir = tmp.path();

        let success = make_result("job-s", JobStatus::Success, Some(100), 1);
        write_job_result(log_dir, "job-s", &success).unwrap();

        std::thread::sleep(std::time::Duration::from_millis(10));

        let failed = make_result("job-f", JobStatus::Failed, Some(200), 1);
        write_job_result(log_dir, "job-f", &failed).unwrap();

        let all = query_project_history(log_dir, 10, None, None).unwrap();
        assert_eq!(all.len(), 2);

        let successes = query_project_history(log_dir, 10, None, Some(JobStatus::Success)).unwrap();
        assert_eq!(successes.len(), 1);
        assert_eq!(successes[0].job_id, "job-s");

        let failures = query_project_history(log_dir, 10, None, Some(JobStatus::Failed)).unwrap();
        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0].job_id, "job-f");
    }

    #[test]
    fn test_init_runner_logging_creates_directory() {
        let tmp = TempDir::new().unwrap();
        let log_dir = tmp.path();
        let job_id = "init-test";

        init_runner_logging(log_dir, job_id, false).unwrap();
        assert!(log_dir.join(job_id).exists());
    }

    #[test]
    fn test_write_stdout_and_stderr() {
        let tmp = TempDir::new().unwrap();
        let log_dir = tmp.path();
        let job_id = "io-test";

        let stdout_path = file::write_stdout(log_dir, job_id, "hello stdout").unwrap();
        let stderr_path = file::write_stderr(log_dir, job_id, "hello stderr").unwrap();

        assert!(stdout_path.ends_with(".stdout.log"));
        assert!(stderr_path.ends_with(".stderr.log"));

        let stdout_content = std::fs::read_to_string(&stdout_path).unwrap();
        assert_eq!(stdout_content, "hello stdout");

        let stderr_content = std::fs::read_to_string(&stderr_path).unwrap();
        assert_eq!(stderr_content, "hello stderr");
    }

    #[test]
    fn test_last_result_yaml_always_written() {
        let tmp = TempDir::new().unwrap();
        let log_dir = tmp.path();
        let job_id = "last-test";

        let result = make_result(job_id, JobStatus::Success, Some(50), 1);
        write_job_result(log_dir, job_id, &result).unwrap();

        let last_path = log_dir.join(job_id).join("last_result.yaml");
        assert!(last_path.exists());

        let contents = std::fs::read_to_string(&last_path).unwrap();
        let parsed: JobResult = serde_yaml::from_str(&contents).unwrap();
        assert_eq!(parsed.job_id, job_id);
    }
}
