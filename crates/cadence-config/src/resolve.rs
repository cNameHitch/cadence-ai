use std::path::PathBuf;
use std::collections::HashMap;
use cadence_models::*;
use crate::global::GlobalConfig;
use crate::project::ProjectConfig;
use crate::ConfigError;

#[derive(Debug, Clone)]
pub struct ResolvedJobConfig {
    pub model: ClaudeModel,
    pub mode: ExecMode,
    pub terminal_app: TerminalApp,
    pub claude_binary: String,
    pub timeout_seconds: u64,
    pub retry_count: u32,
    pub retry_delay_seconds: u64,
    pub notification_method: NotificationMethod,
    pub notify_on: Vec<NotifyTrigger>,
    pub env: HashMap<String, String>,
    pub working_dir: PathBuf,
}

pub fn resolve_job_config(
    global: &GlobalConfig,
    project: &ProjectConfig,
    job: &JobDefinition,
) -> Result<ResolvedJobConfig, ConfigError> {
    let model = job.model
        .or(project.default_model)
        .unwrap_or(global.default_model);

    let mode = job.mode
        .or(project.default_mode)
        .unwrap_or(global.default_mode);

    let claude_binary = resolve_claude_binary(global)?
        .to_string_lossy()
        .to_string();

    Ok(ResolvedJobConfig {
        model,
        mode,
        terminal_app: global.terminal_app,
        claude_binary,
        timeout_seconds: job.timeout_seconds,
        retry_count: job.retry_count,
        retry_delay_seconds: job.retry_delay_seconds,
        notification_method: global.notification_method,
        notify_on: job.notify_on.clone(),
        env: project.env.clone(),
        working_dir: PathBuf::from(&project.path),
    })
}

pub fn resolve_claude_binary(config: &GlobalConfig) -> Result<PathBuf, ConfigError> {
    // 1. Check explicit config
    if let Some(ref binary) = config.claude_binary {
        let path = PathBuf::from(expand_tilde(binary));
        if path.exists() {
            return Ok(path);
        }
    }

    // 2. Search PATH
    if let Ok(path) = which::which("claude") {
        return Ok(path);
    }

    // 3. Check common locations
    let common_paths = [
        "/usr/local/bin/claude",
        "/opt/homebrew/bin/claude",
    ];

    if let Some(home) = dirs::home_dir() {
        let npm_global = home.join(".npm-global/bin/claude");
        if npm_global.exists() {
            return Ok(npm_global);
        }
    }

    for p in &common_paths {
        let path = PathBuf::from(p);
        if path.exists() {
            return Ok(path);
        }
    }

    Err(ConfigError::ClaudeNotFound)
}

pub fn expand_tilde(path: &str) -> String {
    if path.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            return format!("{}{}", home.display(), &path[1..]);
        }
    }
    path.to_string()
}
