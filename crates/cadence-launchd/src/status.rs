use std::process::Command;
use crate::LaunchdError;

#[derive(Debug, Clone)]
pub struct AgentStatus {
    pub label: String,
    pub pid: Option<u32>,
    pub last_exit_status: Option<i32>,
    pub loaded: bool,
}

/// Query launchd for all Cadence agents.
pub fn list_agents(label_prefix: &str) -> Result<Vec<AgentStatus>, LaunchdError> {
    let output = Command::new("launchctl")
        .arg("list")
        .output()
        .map_err(|_| LaunchdError::LaunchctlNotFound)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(LaunchdError::LaunchctlFailed { stderr });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut agents = Vec::new();

    for line in stdout.lines().skip(1) {  // Skip header
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            let label = parts[2];
            if label.starts_with(label_prefix) {
                let pid = parts[0].parse::<u32>().ok();
                let exit_status = parts[1].parse::<i32>().ok();
                agents.push(AgentStatus {
                    label: label.to_string(),
                    pid,
                    last_exit_status: exit_status,
                    loaded: true,
                });
            }
        }
    }

    Ok(agents)
}

/// Query status of a specific agent.
pub fn agent_status(label: &str) -> Result<AgentStatus, LaunchdError> {
    let output = Command::new("launchctl")
        .args(["list", label])
        .output()
        .map_err(|_| LaunchdError::LaunchctlNotFound)?;

    if !output.status.success() {
        return Err(LaunchdError::AgentNotFound { label: label.to_string() });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut pid = None;
    let mut exit_status = None;

    for line in stdout.lines() {
        let line = line.trim();
        if line.starts_with("\"PID\"") || line.starts_with("PID") {
            if let Some(val) = line.split('=').nth(1).or_else(|| line.split_whitespace().nth(1)) {
                pid = val.trim().trim_matches(';').parse().ok();
            }
        }
        if line.starts_with("\"LastExitStatus\"") || line.starts_with("LastExitStatus") {
            if let Some(val) = line.split('=').nth(1).or_else(|| line.split_whitespace().nth(1)) {
                exit_status = val.trim().trim_matches(';').parse().ok();
            }
        }
    }

    Ok(AgentStatus {
        label: label.to_string(),
        pid,
        last_exit_status: exit_status,
        loaded: true,
    })
}
