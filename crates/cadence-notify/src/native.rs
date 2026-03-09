use cadence_models::JobStatus;
use crate::NotifyError;
use std::process::Command;

/// Send notification via macOS native osascript
pub fn send(job_name: &str, status: &JobStatus, message: &str) -> Result<(), NotifyError> {
    let status_prefix = match status {
        JobStatus::Success => "\u{2713}",
        JobStatus::Failed => "\u{2717}",
        JobStatus::TimedOut => "\u{23f1}",
        _ => "\u{25cf}",
    };

    let subtitle = format!("{} {}", status_prefix, job_name);
    // Escape quotes for AppleScript
    let escaped_message = message.replace('\\', "\\\\").replace('"', "\\\"");
    let escaped_subtitle = subtitle.replace('\\', "\\\\").replace('"', "\\\"");

    let script = format!(
        r#"display notification "{}" with title "Cadence AI" subtitle "{}""#,
        escaped_message, escaped_subtitle
    );

    let output = Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .output()
        .map_err(|e| NotifyError::SendFailed { message: e.to_string() })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        tracing::warn!("Native notification failed: {}", stderr);
        // Degrade gracefully - don't fail the job because notification broke
        return Err(NotifyError::SendFailed { message: stderr.to_string() });
    }

    Ok(())
}

/// Build the AppleScript string for a notification (exposed for testing).
#[cfg(test)]
fn build_script(job_name: &str, status: &JobStatus, message: &str) -> String {
    let status_prefix = match status {
        JobStatus::Success => "\u{2713}",
        JobStatus::Failed => "\u{2717}",
        JobStatus::TimedOut => "\u{23f1}",
        _ => "\u{25cf}",
    };

    let subtitle = format!("{} {}", status_prefix, job_name);
    let escaped_message = message.replace('\\', "\\\\").replace('"', "\\\"");
    let escaped_subtitle = subtitle.replace('\\', "\\\\").replace('"', "\\\"");

    format!(
        r#"display notification "{}" with title "Cadence AI" subtitle "{}""#,
        escaped_message, escaped_subtitle
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_format_success() {
        let script = build_script("backup", &JobStatus::Success, "Backup completed");
        assert!(script.contains("Cadence AI"));
        assert!(script.contains("\u{2713} backup"));
        assert!(script.contains("Backup completed"));
        assert!(script.starts_with("display notification"));
    }

    #[test]
    fn script_format_failed() {
        let script = build_script("deploy", &JobStatus::Failed, "Deploy crashed");
        assert!(script.contains("\u{2717} deploy"));
        assert!(script.contains("Deploy crashed"));
    }

    #[test]
    fn script_format_timed_out() {
        let script = build_script("sync", &JobStatus::TimedOut, "Sync timed out");
        assert!(script.contains("\u{23f1} sync"));
        assert!(script.contains("Sync timed out"));
    }

    #[test]
    fn script_format_running() {
        let script = build_script("worker", &JobStatus::Running, "Still going");
        assert!(script.contains("\u{25cf} worker"));
    }

    #[test]
    fn script_format_skipped() {
        let script = build_script("optional", &JobStatus::Skipped, "Skipped step");
        assert!(script.contains("\u{25cf} optional"));
    }

    #[test]
    fn script_escapes_quotes() {
        let script = build_script("test", &JobStatus::Success, r#"He said "hello""#);
        assert!(script.contains(r#"He said \"hello\""#));
    }

    #[test]
    fn script_escapes_backslashes() {
        let script = build_script("test", &JobStatus::Success, r"path\to\file");
        assert!(script.contains(r"path\\to\\file"));
    }
}
