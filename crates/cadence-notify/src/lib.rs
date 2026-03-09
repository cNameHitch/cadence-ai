pub mod native;
pub mod terminal_notifier;
pub mod dispatch;

use cadence_models::{NotificationMethod, JobStatus};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum NotifyError {
    #[error("Failed to send notification: {message}")]
    SendFailed { message: String },
    #[error("Notification tool not found: {tool}")]
    ToolNotFound { tool: String },
}

/// Send a notification for a job result.
pub fn notify(
    method: &NotificationMethod,
    job_name: &str,
    status: &JobStatus,
    message: &str,
) -> Result<(), NotifyError> {
    dispatch::send(method, job_name, status, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notify_none_returns_ok() {
        let result = notify(
            &NotificationMethod::None,
            "test-job",
            &JobStatus::Success,
            "all good",
        );
        assert!(result.is_ok());
    }
}
