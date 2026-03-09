pub mod executor;
pub mod chain;
pub mod template;
pub mod strategy;

use thiserror::Error;
use cadence_models::JobStatus;

#[derive(Debug, Error)]
pub enum PipelineError {
    #[error("Step '{step_id}' failed: {message}")]
    StepFailed { step_id: String, message: String },
    #[error("Pipeline execution error: {0}")]
    ExecutionError(String),
    #[error("Runner error: {0}")]
    RunnerError(String),
}

/// Result of a complete pipeline execution.
#[derive(Debug, Clone)]
pub struct PipelineResult {
    pub pipeline_id: String,
    pub status: PipelineStatus,
    pub steps: Vec<StepResult>,
    pub total_duration: std::time::Duration,
}

#[derive(Debug, Clone)]
pub struct StepResult {
    pub step_id: String,
    pub step_name: String,
    pub status: JobStatus,
    pub output: Option<TaskOutput>,
    pub error: Option<String>,
    pub duration: std::time::Duration,
}

#[derive(Debug, Clone)]
pub enum PipelineStatus {
    AllSucceeded,
    PartialFailure { failed_step: String },
    Failed { failed_step: String },
}

/// Output from a task execution.
#[derive(Debug, Clone)]
pub struct TaskOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub duration: std::time::Duration,
}

/// Trait for executing individual tasks (skill/prompt/command).
/// Uses a synchronous interface -- the runner handles async internally.
pub trait TaskExecutor: Send + Sync {
    fn execute_step(
        &self,
        step_type: &cadence_models::StepTaskType,
        task_ref: &str,
        model: &cadence_models::ClaudeModel,
        project_path: &std::path::Path,
        config: Option<&serde_yaml::Value>,
        stdin: Option<&str>,
    ) -> Result<TaskOutput, PipelineError>;
}
