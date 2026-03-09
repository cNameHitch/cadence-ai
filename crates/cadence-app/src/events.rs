/// Event names emitted from the Rust backend to the frontend via Tauri's event system.

/// Emitted when a job execution result is updated (started, completed, failed).
pub const JOB_RESULT_UPDATED: &str = "job-result-updated";

/// Emitted when a new log line should appear in the terminal view.
pub const LOG_LINE: &str = "log-line";

/// Emitted when configuration files change on disk.
pub const CONFIG_CHANGED: &str = "config-changed";

/// Emitted when launchd agent state changes (loaded/unloaded).
pub const LAUNCHD_STATE_CHANGED: &str = "launchd-state-changed";

/// Emitted when a pipeline step completes.
pub const PIPELINE_STEP_COMPLETE: &str = "pipeline-step-complete";

/// Emitted when the project list changes (added/removed).
pub const PROJECTS_CHANGED: &str = "projects-changed";

/// Emitted when job definitions are modified.
pub const JOBS_CHANGED: &str = "jobs-changed";
