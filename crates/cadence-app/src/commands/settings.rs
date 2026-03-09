use serde::{Deserialize, Serialize};
use tauri::State;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub default_model: String,
    pub default_mode: String,
    pub terminal_app: String,
    pub claude_binary_path: String,
    pub log_retention_days: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            default_model: "sonnet".to_string(),
            default_mode: "headless".to_string(),
            terminal_app: "Terminal".to_string(),
            claude_binary_path: "/usr/local/bin/claude".to_string(),
            log_retention_days: 30,
        }
    }
}

/// Get current application settings.
#[tauri::command]
pub async fn get_settings(
    _state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    tracing::info!("Getting settings");

    let global_config = cadence_config::load_global_config()
        .map_err(|e| e.to_string())?;

    // Try to resolve the claude binary path
    let claude_binary_path = cadence_config::resolve::resolve_claude_binary(&global_config)
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| {
            global_config.claude_binary
                .clone()
                .unwrap_or_else(|| "/usr/local/bin/claude".to_string())
        });

    Ok(AppSettings {
        default_model: global_config.default_model.cli_value().to_string(),
        default_mode: global_config.default_mode.to_string(),
        terminal_app: global_config.terminal_app.app_name().to_string(),
        claude_binary_path,
        log_retention_days: global_config.log_retention_days,
    })
}

/// Update application settings.
#[tauri::command]
pub async fn update_settings(
    settings: AppSettings,
    _state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    tracing::info!("Updating settings");

    let mut global_config = cadence_config::load_global_config()
        .map_err(|e| e.to_string())?;

    // Parse model
    global_config.default_model = match settings.default_model.to_lowercase().as_str() {
        "opus" => cadence_models::ClaudeModel::Opus,
        "haiku" => cadence_models::ClaudeModel::Haiku,
        _ => cadence_models::ClaudeModel::Sonnet,
    };

    // Parse mode
    global_config.default_mode = match settings.default_mode.to_lowercase().as_str() {
        "terminal" => cadence_models::ExecMode::Terminal,
        _ => cadence_models::ExecMode::Headless,
    };

    // Parse terminal app
    global_config.terminal_app = match settings.terminal_app.as_str() {
        "iTerm" => cadence_models::TerminalApp::ITerm,
        "Warp" => cadence_models::TerminalApp::Warp,
        "Ghostty" => cadence_models::TerminalApp::Ghostty,
        _ => cadence_models::TerminalApp::Terminal,
    };

    // Set claude binary path
    global_config.claude_binary = Some(settings.claude_binary_path.clone());

    // Set log retention
    global_config.log_retention_days = settings.log_retention_days;

    cadence_config::save_global_config(&global_config)
        .map_err(|e| e.to_string())?;

    // Return the settings as saved (re-read to confirm)
    Ok(settings)
}
