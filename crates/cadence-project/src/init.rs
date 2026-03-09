use std::path::Path;
use crate::ProjectError;

/// Initialize a .cadence/ directory in the given path.
pub fn init_project(path: &Path, name: &str) -> Result<(), ProjectError> {
    let cadence_dir = path.join(".cadence");

    // Create directory structure
    let subdirs = ["jobs", "pipelines", "skills", "prompts", "commands", "logs", "results"];
    for subdir in &subdirs {
        std::fs::create_dir_all(cadence_dir.join(subdir))?;
    }

    // Write project.yaml only if it doesn't exist (idempotent)
    let project_yaml = cadence_dir.join("project.yaml");
    if !project_yaml.exists() {
        let config = cadence_config::project::ProjectConfig {
            name: name.to_string(),
            path: path.display().to_string(),
            description: String::new(),
            default_model: None,
            default_mode: None,
            env: std::collections::HashMap::new(),
        };
        let yaml = serde_yaml::to_string(&config)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        std::fs::write(&project_yaml, yaml)?;
    }

    Ok(())
}
