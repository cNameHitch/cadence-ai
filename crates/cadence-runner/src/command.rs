use std::path::Path;
use std::collections::HashMap;
use std::process::Stdio;
use std::time::Instant;
use cadence_pipeline::TaskOutput;
use crate::RunnerError;

pub async fn execute_command(
    command_ref: &str,
    shell: &str,
    working_dir: &Path,
    env: &HashMap<String, String>,
    stdin_input: Option<&str>,
) -> Result<TaskOutput, RunnerError> {
    let start = Instant::now();

    let mut cmd = tokio::process::Command::new(shell);
    cmd.arg("-c")
        .arg(command_ref)
        .current_dir(working_dir)
        .envs(env)
        .env_remove("CLAUDECODE")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if stdin_input.is_some() {
        cmd.stdin(Stdio::piped());
    }

    let mut child = cmd.spawn()
        .map_err(|e| RunnerError::CommandExecFailed {
            message: format!("Failed to spawn command: {}", e),
            stderr: String::new(),
            exit_code: -1,
        })?;

    // Write stdin if provided
    if let Some(input) = stdin_input {
        use tokio::io::AsyncWriteExt;
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(input.as_bytes()).await;
            drop(stdin);
        }
    }

    let output = child.wait_with_output().await
        .map_err(|e| RunnerError::CommandExecFailed {
            message: format!("Failed to wait for command: {}", e),
            stderr: String::new(),
            exit_code: -1,
        })?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let exit_code = output.status.code().unwrap_or(-1);

    Ok(TaskOutput {
        stdout,
        stderr,
        exit_code,
        duration: start.elapsed(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_execute_command_captures_stdout_stderr() {
        let env = HashMap::new();
        let result = execute_command(
            "echo hello && echo error >&2",
            "/bin/bash",
            Path::new("/tmp"),
            &env,
            None,
        ).await.unwrap();

        assert_eq!(result.stdout.trim(), "hello");
        assert_eq!(result.stderr.trim(), "error");
        assert_eq!(result.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_command_respects_working_directory() {
        let env = HashMap::new();
        let result = execute_command(
            "pwd",
            "/bin/bash",
            Path::new("/tmp"),
            &env,
            None,
        ).await.unwrap();

        // On macOS /tmp is a symlink to /private/tmp
        let output = result.stdout.trim();
        assert!(
            output == "/tmp" || output == "/private/tmp",
            "Expected /tmp or /private/tmp, got: {}",
            output
        );
        assert_eq!(result.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_command_passes_environment_variables() {
        let mut env = HashMap::new();
        env.insert("CADENCE_TEST_VAR".to_string(), "hello_world".to_string());

        let result = execute_command(
            "echo $CADENCE_TEST_VAR",
            "/bin/bash",
            Path::new("/tmp"),
            &env,
            None,
        ).await.unwrap();

        assert_eq!(result.stdout.trim(), "hello_world");
        assert_eq!(result.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_command_stdin_piping() {
        let env = HashMap::new();
        let result = execute_command(
            "cat",
            "/bin/bash",
            Path::new("/tmp"),
            &env,
            Some("piped input data"),
        ).await.unwrap();

        assert_eq!(result.stdout.trim(), "piped input data");
        assert_eq!(result.exit_code, 0);
    }

    #[tokio::test]
    async fn test_execute_command_nonzero_exit_code() {
        let env = HashMap::new();
        let result = execute_command(
            "exit 42",
            "/bin/bash",
            Path::new("/tmp"),
            &env,
            None,
        ).await.unwrap();

        assert_eq!(result.exit_code, 42);
    }

    #[tokio::test]
    async fn test_execute_command_records_duration() {
        let env = HashMap::new();
        let result = execute_command(
            "sleep 0.1",
            "/bin/bash",
            Path::new("/tmp"),
            &env,
            None,
        ).await.unwrap();

        assert!(result.duration.as_millis() >= 50, "Duration should be at least 50ms");
    }
}
