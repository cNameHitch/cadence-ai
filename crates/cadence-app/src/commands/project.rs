use std::path::Path;
use tauri::State;
use crate::state::{AppState, ProjectSummary};

/// Helper: count jobs for a project path.
fn count_jobs(project_path: &Path) -> usize {
    cadence_config::list_jobs(project_path)
        .map(|jobs| jobs.len())
        .unwrap_or(0)
}

/// Helper: convert a ProjectRef into a ProjectSummary with job count.
fn project_ref_to_summary(p: &cadence_models::ProjectRef) -> ProjectSummary {
    let path = std::path::PathBuf::from(&p.path);
    ProjectSummary {
        id: p.id.clone(),
        name: p.name.clone(),
        path: p.path.clone(),
        job_count: count_jobs(&path),
    }
}

/// List all registered projects.
#[tauri::command]
pub async fn list_projects(
    _state: State<'_, AppState>,
) -> Result<Vec<ProjectSummary>, String> {
    tracing::info!("Listing projects");
    let projects = cadence_project::registry::list_projects()
        .map_err(|e| e.to_string())?;

    let summaries = projects.iter().map(project_ref_to_summary).collect();
    Ok(summaries)
}

/// Get details for a single project.
#[tauri::command]
pub async fn get_project(
    project_id: String,
    _state: State<'_, AppState>,
) -> Result<Option<ProjectSummary>, String> {
    tracing::info!("Getting project: {}", project_id);
    let projects = cadence_config::load_project_registry()
        .map_err(|e| e.to_string())?;

    let found = projects.iter().find(|p| p.id == project_id);
    Ok(found.map(project_ref_to_summary))
}

/// Open/register a project from a filesystem path.
#[tauri::command]
pub async fn open_project(
    path: String,
    _state: State<'_, AppState>,
) -> Result<ProjectSummary, String> {
    tracing::info!("Opening project at: {}", path);
    let project_ref = cadence_project::registry::register_project(Path::new(&path))
        .map_err(|e| e.to_string())?;

    Ok(project_ref_to_summary(&project_ref))
}

/// Remove a project from the registry (does not delete files).
#[tauri::command]
pub async fn remove_project(
    project_id: String,
    _state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Removing project: {}", project_id);
    cadence_project::registry::unregister_project(&project_id)
        .map_err(|e| e.to_string())
}

/// Set the active project.
#[tauri::command]
pub async fn set_active_project(
    project_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Setting active project: {}", project_id);
    let mut active = state.active_project.lock().map_err(|e| e.to_string())?;
    *active = Some(project_id);
    Ok(())
}
