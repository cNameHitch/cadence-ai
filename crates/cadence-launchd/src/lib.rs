pub mod plist_gen;
pub mod calendar;
pub mod lifecycle;
pub mod status;
pub mod sync;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum LaunchdError {
    #[error("Failed to generate plist: {message}")]
    GenerationFailed { message: String },
    #[error("Failed to write plist: {0}")]
    WriteError(#[from] std::io::Error),
    #[error("launchctl command failed: {stderr}")]
    LaunchctlFailed { stderr: String },
    #[error("Agent already loaded: {label}")]
    AlreadyLoaded { label: String },
    #[error("Agent not found: {label}")]
    AgentNotFound { label: String },
    #[error("Permission denied: {message}")]
    PermissionDenied { message: String },
    #[error("launchctl not found")]
    LaunchctlNotFound,
    #[error("Config error: {0}")]
    Config(#[from] cadence_config::ConfigError),
    #[error("Cron error: {0}")]
    Cron(String),
}

pub use plist_gen::{generate_plist, write_plist, label_for_job};
pub use calendar::{cron_to_calendar_intervals, CalendarInterval};
pub use lifecycle::{load_agent, unload_agent, start_agent, remove_agent};
pub use status::{list_agents, agent_status, AgentStatus};
pub use sync::{sync_all, SyncResult};
