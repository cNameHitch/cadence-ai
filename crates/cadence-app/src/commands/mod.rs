pub mod job;
pub mod pipeline;
pub mod project;
pub mod library;
pub mod launchd;
pub mod logs;
pub mod settings;

use std::path::PathBuf;

/// Resolve a project ID to its filesystem path via the project registry.
pub fn find_project_path(project_id: &str) -> Result<PathBuf, String> {
    let projects = cadence_config::load_project_registry()
        .map_err(|e| e.to_string())?;

    projects
        .iter()
        .find(|p| p.id == project_id)
        .map(|p| PathBuf::from(&p.path))
        .ok_or_else(|| format!("Project not found: {}", project_id))
}
