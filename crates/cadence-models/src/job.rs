use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};
use crate::model::ClaudeModel;
use crate::exec::ExecMode;
use crate::task::TaskRef;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobDefinition {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub enabled: bool,
    pub cron: String,
    pub task: TaskRef,
    #[serde(default)]
    pub model: Option<ClaudeModel>,
    #[serde(default)]
    pub mode: Option<ExecMode>,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
    #[serde(default)]
    pub retry_count: u32,
    #[serde(default = "default_retry_delay")]
    pub retry_delay_seconds: u64,
    #[serde(default)]
    pub notify_on: Vec<NotifyTrigger>,
    #[serde(default)]
    pub output: OutputConfig,
}

fn default_timeout() -> u64 { 120 }
fn default_retry_delay() -> u64 { 30 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NotifyTrigger {
    Success,
    Failure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    #[serde(default = "default_true")]
    pub save_result: bool,
    #[serde(default)]
    pub result_format: ResultFormat,
}

impl Default for OutputConfig {
    fn default() -> Self {
        OutputConfig {
            save_result: true,
            result_format: ResultFormat::default(),
        }
    }
}

fn default_true() -> bool { true }

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResultFormat {
    #[default]
    Markdown,
    Json,
    Raw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobResult {
    pub job_id: String,
    pub project_id: String,
    pub status: JobStatus,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<u64>,
    pub exit_code: Option<i32>,
    pub stdout_path: Option<String>,
    pub stderr_path: Option<String>,
    pub result_path: Option<String>,
    pub error_message: Option<String>,
    pub attempt: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Running,
    Success,
    Failed,
    TimedOut,
    Skipped,
}

impl std::fmt::Display for JobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobStatus::Running => write!(f, "running"),
            JobStatus::Success => write!(f, "success"),
            JobStatus::Failed => write!(f, "failed"),
            JobStatus::TimedOut => write!(f, "timed_out"),
            JobStatus::Skipped => write!(f, "skipped"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_config_defaults() {
        let config = OutputConfig::default();
        assert!(config.save_result);
        assert_eq!(config.result_format, ResultFormat::Markdown);
    }

    #[test]
    fn test_output_config_deserialized_defaults() {
        let json = "{}";
        let config: OutputConfig = serde_json::from_str(json).unwrap();
        assert!(config.save_result);
        assert_eq!(config.result_format, ResultFormat::Markdown);
    }

    #[test]
    fn test_result_format_default() {
        assert_eq!(ResultFormat::default(), ResultFormat::Markdown);
    }

    #[test]
    fn test_result_format_serde() {
        for fmt in [ResultFormat::Markdown, ResultFormat::Json, ResultFormat::Raw] {
            let json = serde_json::to_string(&fmt).unwrap();
            let deserialized: ResultFormat = serde_json::from_str(&json).unwrap();
            assert_eq!(fmt, deserialized);
        }
    }

    #[test]
    fn test_notify_trigger_serde() {
        let json = serde_json::to_string(&NotifyTrigger::Success).unwrap();
        assert_eq!(json, "\"success\"");

        let json = serde_json::to_string(&NotifyTrigger::Failure).unwrap();
        assert_eq!(json, "\"failure\"");
    }

    #[test]
    fn test_job_status_display() {
        assert_eq!(format!("{}", JobStatus::Running), "running");
        assert_eq!(format!("{}", JobStatus::Success), "success");
        assert_eq!(format!("{}", JobStatus::Failed), "failed");
        assert_eq!(format!("{}", JobStatus::TimedOut), "timed_out");
        assert_eq!(format!("{}", JobStatus::Skipped), "skipped");
    }

    #[test]
    fn test_job_status_serde_roundtrip() {
        for status in [JobStatus::Running, JobStatus::Success, JobStatus::Failed, JobStatus::TimedOut, JobStatus::Skipped] {
            let json = serde_json::to_string(&status).unwrap();
            let deserialized: JobStatus = serde_json::from_str(&json).unwrap();
            assert_eq!(status, deserialized);
        }
    }

    #[test]
    fn test_job_definition_defaults() {
        let json = r#"{
            "id": "test-job",
            "name": "Test Job",
            "enabled": true,
            "cron": "*/5 * * * *",
            "task": {"type": "command", "ref": "echo hello"}
        }"#;
        let job: JobDefinition = serde_json::from_str(json).unwrap();
        assert_eq!(job.id, "test-job");
        assert_eq!(job.name, "Test Job");
        assert_eq!(job.description, "");
        assert!(job.enabled);
        assert_eq!(job.cron, "*/5 * * * *");
        assert!(job.model.is_none());
        assert!(job.mode.is_none());
        assert_eq!(job.timeout_seconds, 120);
        assert_eq!(job.retry_count, 0);
        assert_eq!(job.retry_delay_seconds, 30);
        assert!(job.notify_on.is_empty());
        assert!(job.output.save_result);
        assert_eq!(job.output.result_format, ResultFormat::Markdown);
    }

    #[test]
    fn test_job_definition_with_all_fields() {
        let json = r#"{
            "id": "full-job",
            "name": "Full Job",
            "description": "A fully specified job",
            "enabled": false,
            "cron": "0 9 * * 1",
            "task": {"type": "prompt", "ref": "weekly-report"},
            "model": "opus",
            "mode": "terminal",
            "timeout_seconds": 300,
            "retry_count": 3,
            "retry_delay_seconds": 60,
            "notify_on": ["success", "failure"],
            "output": {"save_result": false, "result_format": "json"}
        }"#;
        let job: JobDefinition = serde_json::from_str(json).unwrap();
        assert_eq!(job.id, "full-job");
        assert_eq!(job.description, "A fully specified job");
        assert!(!job.enabled);
        assert_eq!(job.model, Some(crate::model::ClaudeModel::Opus));
        assert_eq!(job.mode, Some(crate::exec::ExecMode::Terminal));
        assert_eq!(job.timeout_seconds, 300);
        assert_eq!(job.retry_count, 3);
        assert_eq!(job.retry_delay_seconds, 60);
        assert_eq!(job.notify_on.len(), 2);
        assert!(!job.output.save_result);
        assert_eq!(job.output.result_format, ResultFormat::Json);
    }

    #[test]
    fn test_job_result_serde_roundtrip() {
        let result = JobResult {
            job_id: "j1".to_string(),
            project_id: "p1".to_string(),
            status: JobStatus::Success,
            started_at: Utc::now(),
            finished_at: Some(Utc::now()),
            duration_ms: Some(1500),
            exit_code: Some(0),
            stdout_path: Some("/tmp/out.txt".to_string()),
            stderr_path: None,
            result_path: Some("/tmp/result.md".to_string()),
            error_message: None,
            attempt: 1,
        };
        let json = serde_json::to_string(&result).unwrap();
        let deserialized: JobResult = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.job_id, "j1");
        assert_eq!(deserialized.project_id, "p1");
        assert_eq!(deserialized.status, JobStatus::Success);
        assert_eq!(deserialized.duration_ms, Some(1500));
        assert_eq!(deserialized.exit_code, Some(0));
        assert_eq!(deserialized.attempt, 1);
    }
}
