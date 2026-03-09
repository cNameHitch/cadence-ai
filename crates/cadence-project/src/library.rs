use std::path::Path;
use cadence_models::TaskType;
use crate::{LibraryItem, LibraryScope, ProjectError};

/// Enumerate all skills in a project (local + global).
pub fn list_skills(project_path: &Path) -> Result<Vec<LibraryItem>, ProjectError> {
    let mut items = Vec::new();
    let mut seen_ids = std::collections::HashSet::new();

    // Project skills first (they shadow global)
    let project_skills_dir = project_path.join(".cadence").join("skills");
    if project_skills_dir.is_dir() {
        for entry in std::fs::read_dir(&project_skills_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                if let Some(id) = path.file_name().and_then(|n| n.to_str()) {
                    seen_ids.insert(id.to_string());
                    items.push(LibraryItem {
                        id: id.to_string(),
                        name: id.to_string(),
                        item_type: TaskType::Skill,
                        scope: LibraryScope::Project,
                        path: path.clone(),
                        description: read_skill_description(&path),
                    });
                }
            }
        }
    }

    // Global skills
    let global_skills_dir = cadence_config::cadence_home().join("global").join("skills");
    if global_skills_dir.is_dir() {
        for entry in std::fs::read_dir(&global_skills_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                if let Some(id) = path.file_name().and_then(|n| n.to_str()) {
                    if !seen_ids.contains(id) {
                        items.push(LibraryItem {
                            id: id.to_string(),
                            name: id.to_string(),
                            item_type: TaskType::Skill,
                            scope: LibraryScope::Global,
                            path: path.clone(),
                            description: read_skill_description(&path),
                        });
                    }
                }
            }
        }
    }

    Ok(items)
}

fn read_skill_description(skill_dir: &Path) -> Option<String> {
    let prompt_md = skill_dir.join("PROMPT.md");
    if prompt_md.exists() {
        if let Ok(content) = std::fs::read_to_string(&prompt_md) {
            // Return first non-empty line as description
            return content.lines()
                .find(|l| !l.trim().is_empty())
                .map(|l| l.trim().trim_start_matches('#').trim().to_string());
        }
    }
    None
}

/// Enumerate all prompts in a project (local + global).
pub fn list_prompts(project_path: &Path) -> Result<Vec<LibraryItem>, ProjectError> {
    let mut items = Vec::new();
    let mut seen_ids = std::collections::HashSet::new();

    // Project prompts
    let project_prompts_dir = project_path.join(".cadence").join("prompts");
    if project_prompts_dir.is_dir() {
        for entry in std::fs::read_dir(&project_prompts_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                if let Some(id) = path.file_stem().and_then(|n| n.to_str()) {
                    seen_ids.insert(id.to_string());
                    items.push(LibraryItem {
                        id: id.to_string(),
                        name: id.to_string(),
                        item_type: TaskType::Prompt,
                        scope: LibraryScope::Project,
                        path: path.clone(),
                        description: None,
                    });
                }
            }
        }
    }

    // Global prompts
    let global_prompts_dir = cadence_config::cadence_home().join("global").join("prompts");
    if global_prompts_dir.is_dir() {
        for entry in std::fs::read_dir(&global_prompts_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                if let Some(id) = path.file_stem().and_then(|n| n.to_str()) {
                    if !seen_ids.contains(id) {
                        items.push(LibraryItem {
                            id: id.to_string(),
                            name: id.to_string(),
                            item_type: TaskType::Prompt,
                            scope: LibraryScope::Global,
                            path: path.clone(),
                            description: None,
                        });
                    }
                }
            }
        }
    }

    Ok(items)
}

/// Enumerate all commands in a project (local + global).
pub fn list_commands(project_path: &Path) -> Result<Vec<LibraryItem>, ProjectError> {
    let mut items = Vec::new();

    // Project commands
    let project_cmds_dir = project_path.join(".cadence").join("commands");
    if project_cmds_dir.is_dir() {
        for entry in std::fs::read_dir(&project_cmds_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                if let Some(id) = path.file_stem().and_then(|n| n.to_str()) {
                    items.push(LibraryItem {
                        id: id.to_string(),
                        name: id.to_string(),
                        item_type: TaskType::Command,
                        scope: LibraryScope::Project,
                        path: path.clone(),
                        description: None,
                    });
                }
            }
        }
    }

    // Global commands
    let global_cmds_dir = cadence_config::cadence_home().join("global").join("commands");
    if global_cmds_dir.is_dir() {
        for entry in std::fs::read_dir(&global_cmds_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                if let Some(id) = path.file_stem().and_then(|n| n.to_str()) {
                    items.push(LibraryItem {
                        id: id.to_string(),
                        name: id.to_string(),
                        item_type: TaskType::Command,
                        scope: LibraryScope::Global,
                        path: path.clone(),
                        description: None,
                    });
                }
            }
        }
    }

    Ok(items)
}

/// Enumerate all templates from global library.
pub fn list_templates() -> Result<Vec<LibraryItem>, ProjectError> {
    let mut items = Vec::new();
    let templates_dir = cadence_config::cadence_home().join("global").join("templates");
    if templates_dir.is_dir() {
        for entry in std::fs::read_dir(&templates_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                if let Some(id) = path.file_stem().and_then(|n| n.to_str()) {
                    let name = id.replace(".template", "");
                    items.push(LibraryItem {
                        id: name.clone(),
                        name,
                        item_type: TaskType::Skill, // Templates are generic
                        scope: LibraryScope::Global,
                        path: path.clone(),
                        description: None,
                    });
                }
            }
        }
    }
    Ok(items)
}
