use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum LaunchdAction {
    /// Regenerate all plists, reconcile with launchd
    Sync,
    /// Show all loaded Cadence agents
    Status,
    /// Unload and remove all Cadence agents
    Uninstall,
}

pub async fn run(action: LaunchdAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        LaunchdAction::Sync => {
            let global_config = cadence_config::load_global_config()?;
            let project_refs = cadence_config::load_project_registry()?;
            let runner_path = cadence_config::cadence_home().join("bin").join("cadence-runner");

            if !runner_path.exists() {
                eprintln!("Warning: Runner binary not found at {}", runner_path.display());
                eprintln!("Build with: cargo build --release -p cadence-runner");
            }

            // Build ProjectJobs for sync_all
            let mut project_jobs = Vec::new();
            for proj_ref in &project_refs {
                let project_path = PathBuf::from(&proj_ref.path);
                let jobs = cadence_config::list_jobs(&project_path).unwrap_or_default();
                let env = cadence_config::load_project_config(&project_path)
                    .map(|c| c.env)
                    .unwrap_or_default();
                project_jobs.push(cadence_launchd::sync::ProjectJobs {
                    project_ref: proj_ref.clone(),
                    jobs,
                    env,
                });
            }

            let result = cadence_launchd::sync_all(&global_config, &project_jobs, &runner_path)?;

            println!("Sync complete:");
            println!("  Created: {}", result.created.len());
            println!("  Updated: {}", result.updated.len());
            println!("  Removed: {}", result.removed.len());
            println!("  Unchanged: {}", result.unchanged.len());
            if !result.errors.is_empty() {
                println!("  Errors: {}", result.errors.len());
                for (label, err) in &result.errors {
                    eprintln!("    {}: {}", label, err);
                }
            }
        }
        LaunchdAction::Status => {
            let global_config = cadence_config::load_global_config()?;
            let agents = cadence_launchd::list_agents(&global_config.launchd.label_prefix)?;

            if agents.is_empty() {
                println!("No Cadence agents loaded in launchd.");
                return Ok(());
            }

            let rows: Vec<Vec<String>> = agents.iter().map(|a| vec![
                a.label.clone(),
                a.pid.map(|p| p.to_string()).unwrap_or_else(|| "\u{2014}".to_string()),
                a.last_exit_status.map(|s| s.to_string()).unwrap_or_else(|| "\u{2014}".to_string()),
                if a.loaded { "loaded" } else { "unloaded" }.to_string(),
            ]).collect();

            crate::output::print_table(&["LABEL", "PID", "EXIT STATUS", "STATE"], &rows);
        }
        LaunchdAction::Uninstall => {
            let global_config = cadence_config::load_global_config()?;
            let plist_dir = PathBuf::from(cadence_config::resolve::expand_tilde(&global_config.launchd.plist_dir));

            if !plist_dir.exists() {
                println!("No plists directory found.");
                return Ok(());
            }

            let mut removed = 0;
            for entry in std::fs::read_dir(&plist_dir)? {
                let entry = entry?;
                let path = entry.path();
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if name.starts_with(&global_config.launchd.label_prefix) && name.ends_with(".plist") {
                        let _ = cadence_launchd::remove_agent(&path);
                        removed += 1;
                    }
                }
            }
            println!("Uninstalled {} agents", removed);
        }
    }
    Ok(())
}
