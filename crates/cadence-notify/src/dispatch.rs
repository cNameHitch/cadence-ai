use cadence_models::{NotificationMethod, JobStatus};
use crate::NotifyError;

pub fn send(
    method: &NotificationMethod,
    job_name: &str,
    status: &JobStatus,
    message: &str,
) -> Result<(), NotifyError> {
    match method {
        NotificationMethod::Native => crate::native::send(job_name, status, message),
        NotificationMethod::TerminalNotifier => crate::terminal_notifier::send(job_name, status, message),
        NotificationMethod::None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_none_returns_ok() {
        let result = send(
            &NotificationMethod::None,
            "my-job",
            &JobStatus::Success,
            "completed",
        );
        assert!(result.is_ok());
    }

    #[test]
    fn dispatch_none_with_failed_status() {
        let result = send(
            &NotificationMethod::None,
            "failing-job",
            &JobStatus::Failed,
            "something went wrong",
        );
        assert!(result.is_ok());
    }

    #[test]
    fn dispatch_none_with_timed_out_status() {
        let result = send(
            &NotificationMethod::None,
            "slow-job",
            &JobStatus::TimedOut,
            "took too long",
        );
        assert!(result.is_ok());
    }
}
