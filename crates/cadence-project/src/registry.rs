use std::path::Path;
use cadence_models::ProjectRef;
use crate::ProjectError;

/// Add a project to the global registry.
pub fn register_project(path: &Path) -> Result<ProjectRef, ProjectError> {
    let abs_path = std::fs::canonicalize(path)
        .map_err(|_| ProjectError::InvalidPath { path: path.display().to_string() })?;

    // Check if .cadence exists; if not, initialize
    if !crate::discover::is_cadence_project(&abs_path) {
        let name = abs_path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();
        crate::init::init_project(&abs_path, &name)?;
    }

    let project_config = cadence_config::load_project_config(&abs_path)?;

    let project_ref = ProjectRef {
        id: project_config.name.to_lowercase().replace(' ', "-"),
        name: project_config.name,
        path: abs_path.display().to_string(),
    };

    // Load existing registry and add
    let mut projects = cadence_config::load_project_registry()?;

    // Check for duplicates
    if projects.iter().any(|p| p.path == project_ref.path) {
        return Err(ProjectError::AlreadyRegistered { path: project_ref.path.clone() });
    }

    projects.push(project_ref.clone());
    cadence_config::save_project_registry(&projects)?;

    Ok(project_ref)
}

/// Remove a project from the registry (does NOT delete .cadence/).
pub fn unregister_project(project_id: &str) -> Result<(), ProjectError> {
    let mut projects = cadence_config::load_project_registry()?;
    let original_len = projects.len();
    projects.retain(|p| p.id != project_id);

    if projects.len() == original_len {
        return Err(ProjectError::NotFound { id: project_id.to_string() });
    }

    cadence_config::save_project_registry(&projects)?;
    Ok(())
}

/// List all registered projects.
pub fn list_projects() -> Result<Vec<ProjectRef>, ProjectError> {
    Ok(cadence_config::load_project_registry()?)
}
