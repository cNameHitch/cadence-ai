use serde::{Deserialize, Serialize};
use tauri::State;
use crate::state::AppState;
use crate::commands::find_project_path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryItem {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub item_type: String,
    pub icon: String,
    pub scope: String,
    pub description: Option<String>,
}

/// Convert a cadence_project::LibraryItem to the frontend LibraryItem.
fn convert_item(item: &cadence_project::LibraryItem) -> LibraryItem {
    let item_type = item.item_type.to_string();
    let icon = match item.item_type {
        cadence_models::TaskType::Skill => "wand".to_string(),
        cadence_models::TaskType::Prompt => "message-square".to_string(),
        cadence_models::TaskType::Command => "terminal".to_string(),
        cadence_models::TaskType::Pipeline => "git-branch".to_string(),
    };
    let scope = match item.scope {
        cadence_project::LibraryScope::Global => "global".to_string(),
        cadence_project::LibraryScope::Project => "project".to_string(),
    };

    LibraryItem {
        id: item.id.clone(),
        name: item.name.clone(),
        item_type,
        icon,
        scope,
        description: item.description.clone(),
    }
}

/// List all global library items (skills, prompts, commands).
#[tauri::command]
pub async fn list_global_library(
    _state: State<'_, AppState>,
) -> Result<Vec<LibraryItem>, String> {
    tracing::info!("Listing global library items");

    let global_dir = cadence_config::cadence_home().join("global");
    let mut items = Vec::new();

    // List global skills, prompts, commands
    if let Ok(skills) = cadence_project::library::list_skills(&global_dir) {
        items.extend(skills.iter().filter(|i| i.scope == cadence_project::LibraryScope::Global).map(convert_item));
    }
    if let Ok(prompts) = cadence_project::library::list_prompts(&global_dir) {
        items.extend(prompts.iter().filter(|i| i.scope == cadence_project::LibraryScope::Global).map(convert_item));
    }
    if let Ok(commands) = cadence_project::library::list_commands(&global_dir) {
        items.extend(commands.iter().filter(|i| i.scope == cadence_project::LibraryScope::Global).map(convert_item));
    }

    Ok(items)
}

/// List project-scoped library items.
#[tauri::command]
pub async fn list_project_library(
    project_id: String,
    _state: State<'_, AppState>,
) -> Result<Vec<LibraryItem>, String> {
    tracing::info!("Listing library items for project: {}", project_id);
    let project_path = find_project_path(&project_id)?;

    let mut items = Vec::new();

    if let Ok(skills) = cadence_project::library::list_skills(&project_path) {
        items.extend(skills.iter().map(convert_item));
    }
    if let Ok(prompts) = cadence_project::library::list_prompts(&project_path) {
        items.extend(prompts.iter().map(convert_item));
    }
    if let Ok(commands) = cadence_project::library::list_commands(&project_path) {
        items.extend(commands.iter().map(convert_item));
    }

    Ok(items)
}

/// Import a library item into a project.
#[tauri::command]
pub async fn add_library_item(
    project_id: String,
    item_id: String,
    _state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Adding library item {} to project {}", item_id, project_id);
    Err("Adding library items is not yet implemented".to_string())
}
