use std::path::{Path, PathBuf};
use crate::ProjectError;

/// Resolve a skill reference to its filesystem path.
/// Search order: project -> global
pub fn resolve_skill(project_path: &Path, skill_ref: &str) -> Result<PathBuf, ProjectError> {
    // 1. Check project skills
    let project_skill = project_path.join(".cadence").join("skills").join(skill_ref);
    if project_skill.is_dir() && project_skill.join("PROMPT.md").is_file() {
        return Ok(project_skill);
    }

    // 2. Check global skills
    let global_skill = cadence_config::cadence_home().join("global").join("skills").join(skill_ref);
    if global_skill.is_dir() && global_skill.join("PROMPT.md").is_file() {
        return Ok(global_skill);
    }

    Err(ProjectError::SkillNotFound { skill_ref: skill_ref.to_string() })
}

/// Resolve a prompt reference to its content.
pub fn resolve_prompt(project_path: &Path, prompt_ref: &str) -> Result<String, ProjectError> {
    if prompt_ref.starts_with("./") || prompt_ref.starts_with('/') {
        // File path
        let path = if prompt_ref.starts_with("./") {
            project_path.join(prompt_ref)
        } else {
            PathBuf::from(prompt_ref)
        };

        std::fs::read_to_string(&path)
            .map_err(|_| ProjectError::PromptNotFound { path: path.display().to_string() })
    } else {
        // Named prompt — search project then global directories
        let name_with_ext = if prompt_ref.ends_with(".md") {
            prompt_ref.to_string()
        } else {
            format!("{}.md", prompt_ref)
        };

        // 1. Check project prompts
        let project_prompt = project_path.join(".cadence").join("prompts").join(&name_with_ext);
        if project_prompt.is_file() {
            return std::fs::read_to_string(&project_prompt)
                .map_err(|_| ProjectError::PromptNotFound { path: project_prompt.display().to_string() });
        }

        // 2. Check global prompts
        let global_prompt = cadence_config::cadence_home().join("global").join("prompts").join(&name_with_ext);
        if global_prompt.is_file() {
            return std::fs::read_to_string(&global_prompt)
                .map_err(|_| ProjectError::PromptNotFound { path: global_prompt.display().to_string() });
        }

        // 3. Fall back to inline prompt string
        Ok(prompt_ref.to_string())
    }
}
