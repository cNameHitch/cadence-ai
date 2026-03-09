use serde::{Serialize, Deserialize};
use cadence_models::{ClaudeModel, ExecMode, TerminalApp, NotificationMethod};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalConfig {
    #[serde(default)]
    pub default_model: ClaudeModel,
    #[serde(default)]
    pub default_mode: ExecMode,
    #[serde(default)]
    pub terminal_app: TerminalApp,
    #[serde(default)]
    pub claude_binary: Option<String>,
    #[serde(default = "default_log_retention")]
    pub log_retention_days: u32,
    #[serde(default = "default_max_concurrent")]
    pub max_concurrent_jobs: u32,
    #[serde(default)]
    pub notification_method: NotificationMethod,
    #[serde(default)]
    pub launchd: LaunchdConfig,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        GlobalConfig {
            default_model: ClaudeModel::default(),
            default_mode: ExecMode::default(),
            terminal_app: TerminalApp::default(),
            claude_binary: None,
            log_retention_days: default_log_retention(),
            max_concurrent_jobs: default_max_concurrent(),
            notification_method: NotificationMethod::default(),
            launchd: LaunchdConfig::default(),
        }
    }
}

fn default_log_retention() -> u32 { 30 }
fn default_max_concurrent() -> u32 { 3 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchdConfig {
    #[serde(default = "default_plist_dir")]
    pub plist_dir: String,
    #[serde(default = "default_label_prefix")]
    pub label_prefix: String,
}

impl Default for LaunchdConfig {
    fn default() -> Self {
        LaunchdConfig {
            plist_dir: default_plist_dir(),
            label_prefix: default_label_prefix(),
        }
    }
}

fn default_plist_dir() -> String { "~/Library/LaunchAgents".to_string() }
fn default_label_prefix() -> String { "com.cadence".to_string() }
