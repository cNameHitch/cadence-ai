use serde::{Deserialize, Serialize};
use tauri::State;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchdStatus {
    pub total_agents: usize,
    pub active_agents: usize,
    pub agents: Vec<AgentStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentStatus {
    pub label: String,
    pub job_id: String,
    pub loaded: bool,
    pub pid: Option<u32>,
}

/// Convert a cadence_launchd::AgentStatus to the frontend AgentStatus.
fn convert_agent(agent: &cadence_launchd::AgentStatus, label_prefix: &str) -> AgentStatus {
    // Extract job_id from label: "com.cadence.project-id.job-id" -> "job-id"
    let job_id = agent.label
        .strip_prefix(label_prefix)
        .and_then(|rest| rest.strip_prefix('.'))
        .and_then(|rest| {
            // rest is "project-id.job-id"; take last segment
            rest.rsplit_once('.').map(|(_, job)| job.to_string())
        })
        .unwrap_or_else(|| agent.label.clone());

    AgentStatus {
        label: agent.label.clone(),
        job_id,
        loaded: agent.loaded,
        pid: agent.pid,
    }
}

/// Get launchd agent status for all jobs.
#[tauri::command]
pub async fn get_launchd_status(
    _state: State<'_, AppState>,
) -> Result<LaunchdStatus, String> {
    tracing::info!("Getting launchd status");

    let global_config = cadence_config::load_global_config()
        .map_err(|e| e.to_string())?;

    let agents = cadence_launchd::list_agents(&global_config.launchd.label_prefix)
        .map_err(|e| e.to_string())?;

    let active_agents = agents.iter().filter(|a| a.pid.is_some()).count();
    let converted: Vec<AgentStatus> = agents.iter()
        .map(|a| convert_agent(a, &global_config.launchd.label_prefix))
        .collect();

    Ok(LaunchdStatus {
        total_agents: converted.len(),
        active_agents,
        agents: converted,
    })
}

/// Sync all job plists to launchd (install/update agents).
#[tauri::command]
pub async fn sync_launchd(
    _state: State<'_, AppState>,
) -> Result<LaunchdStatus, String> {
    tracing::info!("Syncing launchd agents");

    let global_config = cadence_config::load_global_config()
        .map_err(|e| e.to_string())?;

    // Resolve the runner binary path
    let runner_binary = cadence_config::resolve::resolve_claude_binary(&global_config)
        .map_err(|e| e.to_string())?;

    // Build ProjectJobs for all registered projects
    let projects = cadence_config::load_project_registry()
        .map_err(|e| e.to_string())?;

    let mut project_jobs = Vec::new();
    for p in &projects {
        let project_path = std::path::PathBuf::from(&p.path);
        let jobs = cadence_config::list_jobs(&project_path)
            .unwrap_or_default();

        let env = cadence_config::load_project_config(&project_path)
            .map(|cfg| cfg.env)
            .unwrap_or_default();

        project_jobs.push(cadence_launchd::sync::ProjectJobs {
            project_ref: p.clone(),
            jobs,
            env,
        });
    }

    let sync_result = cadence_launchd::sync_all(&global_config, &project_jobs, &runner_binary)
        .map_err(|e| e.to_string())?;

    tracing::info!(
        "Sync complete: {} created, {} updated, {} removed, {} unchanged, {} errors",
        sync_result.created.len(),
        sync_result.updated.len(),
        sync_result.removed.len(),
        sync_result.unchanged.len(),
        sync_result.errors.len(),
    );

    // Return fresh status after sync
    let agents = cadence_launchd::list_agents(&global_config.launchd.label_prefix)
        .map_err(|e| e.to_string())?;

    let active_agents = agents.iter().filter(|a| a.pid.is_some()).count();
    let converted: Vec<AgentStatus> = agents.iter()
        .map(|a| convert_agent(a, &global_config.launchd.label_prefix))
        .collect();

    Ok(LaunchdStatus {
        total_agents: converted.len(),
        active_agents,
        agents: converted,
    })
}

/// Uninstall all cadence launchd agents.
#[tauri::command]
pub async fn uninstall_launchd(
    _state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Uninstalling all launchd agents");

    let global_config = cadence_config::load_global_config()
        .map_err(|e| e.to_string())?;

    let plist_dir = std::path::PathBuf::from(
        cadence_config::resolve::expand_tilde(&global_config.launchd.plist_dir)
    );

    if !plist_dir.exists() {
        return Ok(());
    }

    let entries = std::fs::read_dir(&plist_dir)
        .map_err(|e| e.to_string())?;

    let mut errors = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
            if filename.starts_with(&global_config.launchd.label_prefix) && filename.ends_with(".plist") {
                if let Err(e) = cadence_launchd::remove_agent(&path) {
                    errors.push(format!("{}: {}", filename, e));
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!("Some agents failed to uninstall: {}", errors.join("; ")))
    }
}
