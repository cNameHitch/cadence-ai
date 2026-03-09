use std::path::Path;

/// Check if a directory contains a .cadence/ project.
pub fn is_cadence_project(path: &Path) -> bool {
    path.join(".cadence").is_dir() && path.join(".cadence").join("project.yaml").is_file()
}
