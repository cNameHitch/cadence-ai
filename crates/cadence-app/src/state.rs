use serde::{Deserialize, Serialize};
use std::sync::Mutex;

/// Shared application state managed by Tauri.
/// Wraps interior mutability so command handlers can read/write concurrently.
pub struct AppState {
    pub active_project: Mutex<Option<String>>,
    pub config_dir: String,
    pub terminal_logs: Mutex<Vec<TerminalLine>>,
}

impl AppState {
    pub fn new() -> Self {
        let config_dir = dirs_config_path();
        Self {
            active_project: Mutex::new(None),
            config_dir,
            terminal_logs: Mutex::new(vec![
                TerminalLine {
                    line_type: "system".to_string(),
                    text: "cadence v1.0.0 -- Claude Automation Platform".to_string(),
                    timestamp: None,
                },
                TerminalLine {
                    line_type: "system".to_string(),
                    text: "Waiting for backend initialization...".to_string(),
                    timestamp: None,
                },
                TerminalLine {
                    line_type: "prompt".to_string(),
                    text: "Watching for schedule triggers...".to_string(),
                    timestamp: None,
                },
            ]),
        }
    }
}

/// Resolve the Cadence config directory (~/.cadence/).
fn dirs_config_path() -> String {
    if let Some(home) = std::env::var_os("HOME") {
        let mut p = std::path::PathBuf::from(home);
        p.push(".cadence");
        p.to_string_lossy().into_owned()
    } else {
        "~/.cadence".to_string()
    }
}

/// Lightweight project summary returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub path: String,
    pub job_count: usize,
}

/// A single log line for the terminal view.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalLine {
    #[serde(rename = "type")]
    pub line_type: String,
    pub text: String,
    pub timestamp: Option<String>,
}
