pub mod execute;
pub mod skill;
pub mod prompt;
pub mod command;
pub mod terminal;
pub mod claude;
pub mod output;
pub mod retry;

use thiserror::Error;
use cadence_config::ConfigError;
use cadence_pipeline::PipelineError;

#[derive(Debug, Error)]
pub enum RunnerError {
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    #[error("Claude CLI execution failed: {message}\nstderr: {stderr}")]
    ClaudeExecFailed { message: String, stderr: String, exit_code: i32 },

    #[error("Command execution failed: {message}\nstderr: {stderr}")]
    CommandExecFailed { message: String, stderr: String, exit_code: i32 },

    #[error("Task timed out after {seconds}s")]
    Timeout { seconds: u64 },

    #[error("Skill not found: {skill_ref} (searched project and global)")]
    SkillNotFound { skill_ref: String },

    #[error("Prompt file not found: {path}")]
    PromptFileNotFound { path: String },

    #[error("Pipeline error: {0}")]
    Pipeline(#[from] PipelineError),

    #[error("Terminal spawn failed: {message}")]
    TerminalSpawnFailed { message: String },

    #[error("Failed to write output: {0}")]
    OutputWrite(#[from] std::io::Error),

    #[error("Project error: {0}")]
    Project(String),
}
