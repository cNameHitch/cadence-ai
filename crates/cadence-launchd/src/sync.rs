use std::path::{Path, PathBuf};
use std::collections::HashMap;
use cadence_models::{JobDefinition, ProjectRef};
use cadence_config::global::GlobalConfig;
use crate::LaunchdError;

/// A project with its resolved jobs, ready for sync.
pub struct ProjectJobs {
    pub project_ref: ProjectRef,
    pub jobs: Vec<JobDefinition>,
    pub env: HashMap<String, String>,
}

#[derive(Debug, Default)]
pub struct SyncResult {
    pub created: Vec<String>,
    pub updated: Vec<String>,
    pub removed: Vec<String>,
    pub unchanged: Vec<String>,
    pub errors: Vec<(String, String)>,
}

/// Full synchronization: reconcile all plists with all enabled jobs.
///
/// For each project's jobs, generates plists for enabled jobs,
/// removes plists for disabled jobs, and cleans up orphaned plists.
pub fn sync_all(
    global_config: &GlobalConfig,
    projects: &[ProjectJobs],
    runner_binary: &Path,
) -> Result<SyncResult, LaunchdError> {
    let mut result = SyncResult::default();
    let plist_dir = PathBuf::from(cadence_config::resolve::expand_tilde(&global_config.launchd.plist_dir));
    std::fs::create_dir_all(&plist_dir)?;

    // Collect all expected labels
    let mut expected_labels = std::collections::HashSet::new();

    // For each project, generate plists for enabled jobs
    for project in projects {
        let project_path = PathBuf::from(&project.project_ref.path);

        for job in &project.jobs {
            let label = crate::label_for_job(
                &global_config.launchd.label_prefix,
                &project.project_ref.id,
                &job.id,
            );
            expected_labels.insert(label.clone());

            if !job.enabled {
                // Remove plist if exists
                let plist_path = plist_dir.join(format!("{}.plist", label));
                if plist_path.exists() {
                    match crate::remove_agent(&plist_path) {
                        Ok(_) => result.removed.push(label),
                        Err(e) => result.errors.push((label, e.to_string())),
                    }
                }
                continue;
            }

            let plist_path = plist_dir.join(format!("{}.plist", label));

            // Generate new plist content
            let new_content = match crate::generate_plist(
                job,
                &project_path,
                &project.project_ref.id,
                runner_binary,
                &global_config.launchd,
                &project.env,
            ) {
                Ok(content) => content,
                Err(e) => {
                    result.errors.push((label, e.to_string()));
                    continue;
                }
            };

            if plist_path.exists() {
                // Check if content changed
                let existing = std::fs::read_to_string(&plist_path).unwrap_or_default();
                if existing == new_content {
                    result.unchanged.push(label);
                    continue;
                }

                // Update: unload, write, load
                let _ = crate::unload_agent(&plist_path);
                std::fs::write(&plist_path, &new_content)?;
                match crate::load_agent(&plist_path) {
                    Ok(_) => result.updated.push(label),
                    Err(e) => result.errors.push((label, e.to_string())),
                }
            } else {
                // Create new
                // Ensure log directory exists
                let log_dir = project_path.join(".cadence").join("logs").join(&job.id);
                let _ = std::fs::create_dir_all(&log_dir);

                std::fs::write(&plist_path, &new_content)?;
                match crate::load_agent(&plist_path) {
                    Ok(_) => result.created.push(label),
                    Err(e) => result.errors.push((label, e.to_string())),
                }
            }
        }
    }

    // Remove orphaned plists
    if let Ok(entries) = std::fs::read_dir(&plist_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                if filename.starts_with(&global_config.launchd.label_prefix) && filename.ends_with(".plist") {
                    let label = filename.trim_end_matches(".plist");
                    if !expected_labels.contains(label) {
                        match crate::remove_agent(&path) {
                            Ok(_) => result.removed.push(label.to_string()),
                            Err(e) => result.errors.push((label.to_string(), e.to_string())),
                        }
                    }
                }
            }
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sync_result_default() {
        let result = SyncResult::default();
        assert!(result.created.is_empty());
        assert!(result.updated.is_empty());
        assert!(result.removed.is_empty());
        assert!(result.unchanged.is_empty());
        assert!(result.errors.is_empty());
    }
}
