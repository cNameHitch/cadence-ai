use serde::{Deserialize, Serialize};
use tauri::State;
use crate::state::{AppState, TerminalLine};
use crate::commands::find_project_path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub job_id: String,
    pub job_name: String,
    pub project_id: String,
    pub status: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub duration_ms: Option<u64>,
    pub exit_code: Option<i32>,
    pub error_message: Option<String>,
    pub output_preview: Option<String>,
    pub has_stdout: bool,
    pub has_stderr: bool,
    pub has_result: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunDetail {
    pub job_id: String,
    pub job_name: String,
    pub status: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub duration_ms: Option<u64>,
    pub exit_code: Option<i32>,
    pub error_message: Option<String>,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
    pub result: Option<String>,
}

/// Convert a JobResult to a HistoryEntry.
fn result_to_entry(r: &cadence_models::JobResult, project_path: &std::path::Path) -> HistoryEntry {
    // Try to resolve job name from the job definition
    let job_name = cadence_config::load_job(project_path, &r.job_id)
        .map(|j| j.name)
        .unwrap_or_else(|_| r.job_id.clone());

    let output_preview = r.result_path.as_ref().and_then(|path| {
        std::fs::read_to_string(path).ok().map(|content| {
            content.chars().take(200).collect()
        })
    }).or_else(|| {
        r.stdout_path.as_ref().and_then(|path| {
            std::fs::read_to_string(path).ok().map(|content| {
                content.chars().take(200).collect()
            })
        })
    });

    HistoryEntry {
        job_id: r.job_id.clone(),
        job_name,
        project_id: r.project_id.clone(),
        status: r.status.to_string(),
        started_at: r.started_at.to_rfc3339(),
        finished_at: r.finished_at.map(|t| t.to_rfc3339()),
        duration_ms: r.duration_ms,
        exit_code: r.exit_code,
        error_message: r.error_message.clone(),
        output_preview,
        has_stdout: r.stdout_path.as_ref().map(|p| std::path::Path::new(p).is_file()).unwrap_or(false),
        has_stderr: r.stderr_path.as_ref().map(|p| std::path::Path::new(p).is_file()).unwrap_or(false),
        has_result: r.result_path.as_ref().map(|p| std::path::Path::new(p).is_file()).unwrap_or(false),
    }
}

/// Get execution history for a project.
#[tauri::command]
pub async fn get_history(
    project_id: String,
    limit: Option<usize>,
    _state: State<'_, AppState>,
) -> Result<Vec<HistoryEntry>, String> {
    tracing::info!("Getting history for project: {} (limit: {:?})", project_id, limit);
    let project_path = find_project_path(&project_id)?;

    let log_dir = project_path.join(".cadence").join("logs");
    let results = cadence_logger::query_project_history(
        &log_dir,
        limit.unwrap_or(50),
        None,
        None,
    ).map_err(|e| e.to_string())?;

    let entries = results.iter()
        .map(|r| result_to_entry(r, &project_path))
        .collect();
    Ok(entries)
}

/// Get full detail for a specific run by job_id and started_at timestamp.
#[tauri::command]
pub async fn get_run_detail(
    project_id: String,
    job_id: String,
    started_at: String,
    _state: State<'_, AppState>,
) -> Result<RunDetail, String> {
    let project_path = find_project_path(&project_id)?;
    let log_dir = project_path.join(".cadence").join("logs");

    // Find the matching result
    let results = cadence_logger::query::job_history(&log_dir, &job_id, 100);
    let results = results.map_err(|e| e.to_string())?;

    let result = results.iter()
        .find(|r| r.started_at.to_rfc3339() == started_at)
        .ok_or_else(|| format!("Run not found: {} at {}", job_id, started_at))?;

    let job_name = cadence_config::load_job(&project_path, &job_id)
        .map(|j| j.name)
        .unwrap_or_else(|_| job_id.clone());

    let stdout = result.stdout_path.as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok());
    let stderr = result.stderr_path.as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok());
    let result_content = result.result_path.as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok());

    Ok(RunDetail {
        job_id: result.job_id.clone(),
        job_name,
        status: result.status.to_string(),
        started_at: result.started_at.to_rfc3339(),
        finished_at: result.finished_at.map(|t| t.to_rfc3339()),
        duration_ms: result.duration_ms,
        exit_code: result.exit_code,
        error_message: result.error_message.clone(),
        stdout,
        stderr,
        result: result_content,
    })
}

/// Get recent terminal log lines.
#[tauri::command]
pub async fn get_terminal_logs(
    limit: Option<usize>,
    state: State<'_, AppState>,
) -> Result<Vec<TerminalLine>, String> {
    tracing::info!("Getting terminal logs (limit: {:?})", limit);
    let logs = state.terminal_logs.lock().map_err(|e| e.to_string())?;
    let limit = limit.unwrap_or(logs.len());
    let start = logs.len().saturating_sub(limit);
    Ok(logs[start..].to_vec())
}

/// Clear terminal log history.
#[tauri::command]
pub async fn clear_terminal_logs(
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Clearing terminal logs");
    let mut logs = state.terminal_logs.lock().map_err(|e| e.to_string())?;
    logs.clear();
    Ok(())
}
