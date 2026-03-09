use cadence_models::TerminalApp;
use cadence_pipeline::TaskOutput;
use crate::RunnerError;
use std::time::Instant;

pub async fn execute_in_terminal(
    command: &str,
    terminal_app: &TerminalApp,
) -> Result<TaskOutput, RunnerError> {
    let start = Instant::now();

    // Escape the command for embedding inside AppleScript double-quoted strings:
    // backslashes must be doubled, then double quotes escaped with backslash
    let escaped = command
        .replace('\\', "\\\\")
        .replace('"', "\\\"");

    let template = terminal_app.osascript_template();
    let script = template.replace("{COMMAND}", &escaped);

    let output = tokio::process::Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .output()
        .await
        .map_err(|e| RunnerError::TerminalSpawnFailed {
            message: format!("Failed to execute osascript: {}", e),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(RunnerError::TerminalSpawnFailed {
            message: format!("osascript failed: {}", stderr),
        });
    }

    // Terminal mode returns immediately
    Ok(TaskOutput {
        stdout: String::new(),
        stderr: String::new(),
        exit_code: 0,
        duration: start.elapsed(),
    })
}
