use std::path::PathBuf;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use std::process::Stdio;
use cadence_config::ResolvedJobConfig;
use cadence_pipeline::TaskOutput;
use crate::RunnerError;

pub struct ClaudeInvocation {
    pub binary: PathBuf,
    pub args: Vec<String>,
    pub working_dir: PathBuf,
    pub env: HashMap<String, String>,
    pub stdin: Option<String>,
    pub timeout: Duration,
}

impl ClaudeInvocation {
    pub fn new(resolved: &ResolvedJobConfig) -> Self {
        ClaudeInvocation {
            binary: PathBuf::from(&resolved.claude_binary),
            args: Vec::new(),
            working_dir: resolved.working_dir.clone(),
            env: resolved.env.clone(),
            stdin: None,
            timeout: Duration::from_secs(resolved.timeout_seconds),
        }
    }

    pub async fn run(&self) -> Result<TaskOutput, RunnerError> {
        let start = Instant::now();

        let mut cmd = tokio::process::Command::new(&self.binary);
        cmd.args(&self.args)
            .current_dir(&self.working_dir)
            .envs(&self.env)
            .env_remove("CLAUDECODE")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if self.stdin.is_some() {
            cmd.stdin(Stdio::piped());
        }

        let mut child = cmd.spawn()
            .map_err(|e| RunnerError::ClaudeExecFailed {
                message: format!("Failed to spawn Claude CLI: {}", e),
                stderr: String::new(),
                exit_code: -1,
            })?;

        // Write stdin
        if let Some(ref input) = self.stdin {
            use tokio::io::AsyncWriteExt;
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(input.as_bytes()).await;
                drop(stdin);
            }
        }

        // Wait with timeout
        let result = tokio::time::timeout(self.timeout, child.wait_with_output()).await;

        match result {
            Ok(Ok(output)) => {
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                let exit_code = output.status.code().unwrap_or(-1);

                if exit_code != 0 {
                    return Err(RunnerError::ClaudeExecFailed {
                        message: format!("Claude CLI exited with code {}", exit_code),
                        stderr,
                        exit_code,
                    });
                }

                Ok(TaskOutput {
                    stdout,
                    stderr,
                    exit_code,
                    duration: start.elapsed(),
                })
            }
            Ok(Err(e)) => {
                Err(RunnerError::ClaudeExecFailed {
                    message: format!("Failed to wait for Claude CLI: {}", e),
                    stderr: String::new(),
                    exit_code: -1,
                })
            }
            Err(_) => {
                // Timeout - try to kill the process
                // child is consumed by wait_with_output, so we can't kill it here
                // In practice, tokio drops the child which sends SIGKILL
                Err(RunnerError::Timeout { seconds: self.timeout.as_secs() })
            }
        }
    }
}
