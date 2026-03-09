use cadence_models::JobStatus;
use crate::NotifyError;
use std::process::Command;

/// Send notification via terminal-notifier CLI
pub fn send(job_name: &str, status: &JobStatus, message: &str) -> Result<(), NotifyError> {
    let status_prefix = match status {
        JobStatus::Success => "\u{2713}",
        JobStatus::Failed => "\u{2717}",
        JobStatus::TimedOut => "\u{23f1}",
        _ => "\u{25cf}",
    };

    let subtitle = format!("{} {}", status_prefix, job_name);

    // Check if terminal-notifier is available
    let which_result = Command::new("which")
        .arg("terminal-notifier")
        .output();

    match which_result {
        Ok(output) if output.status.success() => {},
        _ => {
            tracing::warn!("terminal-notifier not installed, skipping notification");
            return Err(NotifyError::ToolNotFound { tool: "terminal-notifier".to_string() });
        }
    }

    let output = Command::new("terminal-notifier")
        .args([
            "-title", "Cadence AI",
            "-subtitle", &subtitle,
            "-message", message,
            "-group", &format!("cadence-{}", job_name),
        ])
        .output()
        .map_err(|e| NotifyError::SendFailed { message: e.to_string() })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        tracing::warn!("terminal-notifier failed: {}", stderr);
        return Err(NotifyError::SendFailed { message: stderr.to_string() });
    }

    Ok(())
}

/// Build the arguments that would be passed to terminal-notifier (exposed for testing).
#[cfg(test)]
fn build_args(job_name: &str, status: &JobStatus, message: &str) -> Vec<String> {
    let status_prefix = match status {
        JobStatus::Success => "\u{2713}",
        JobStatus::Failed => "\u{2717}",
        JobStatus::TimedOut => "\u{23f1}",
        _ => "\u{25cf}",
    };

    let subtitle = format!("{} {}", status_prefix, job_name);

    vec![
        "-title".to_string(), "Cadence AI".to_string(),
        "-subtitle".to_string(), subtitle,
        "-message".to_string(), message.to_string(),
        "-group".to_string(), format!("cadence-{}", job_name),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_format_success() {
        let args = build_args("backup", &JobStatus::Success, "Backup completed");
        assert_eq!(args[0], "-title");
        assert_eq!(args[1], "Cadence AI");
        assert_eq!(args[2], "-subtitle");
        assert!(args[3].contains("\u{2713} backup"));
        assert_eq!(args[4], "-message");
        assert_eq!(args[5], "Backup completed");
        assert_eq!(args[6], "-group");
        assert_eq!(args[7], "cadence-backup");
    }

    #[test]
    fn args_format_failed() {
        let args = build_args("deploy", &JobStatus::Failed, "Deploy crashed");
        assert!(args[3].contains("\u{2717} deploy"));
        assert_eq!(args[5], "Deploy crashed");
    }

    #[test]
    fn args_format_timed_out() {
        let args = build_args("sync", &JobStatus::TimedOut, "Sync timed out");
        assert!(args[3].contains("\u{23f1} sync"));
    }

    #[test]
    fn args_format_running() {
        let args = build_args("worker", &JobStatus::Running, "Still going");
        assert!(args[3].contains("\u{25cf} worker"));
    }

    #[test]
    fn args_group_uses_job_name() {
        let args = build_args("my-cron-job", &JobStatus::Success, "done");
        assert_eq!(args[7], "cadence-my-cron-job");
    }
}
