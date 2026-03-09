use serde::{Deserialize, Serialize};
use tauri::State;
use crate::state::AppState;
use crate::commands::find_project_path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled: bool,
    pub cron: String,
    pub task_type: String,
    pub task_ref: String,
    pub model: Option<String>,
    pub mode: String,
    pub project: String,
    pub last_run: Option<LastRunView>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LastRunView {
    pub status: String,
    pub ts: i64,
    pub duration: String,
    pub output: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateJobRequest {
    pub name: String,
    pub description: Option<String>,
    pub cron: String,
    pub task_type: String,
    pub task_ref: String,
    pub model: Option<String>,
    pub mode: Option<String>,
    pub project: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateJobRequest {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub cron: Option<String>,
    pub model: Option<String>,
    pub mode: Option<String>,
    pub enabled: Option<bool>,
}

/// Extract task_type and task_ref strings from a TaskRef enum.
fn extract_task_info(task: &cadence_models::TaskRef) -> (String, String) {
    match task {
        cadence_models::TaskRef::Skill { skill_ref, .. } => {
            ("skill".to_string(), skill_ref.clone())
        }
        cadence_models::TaskRef::Prompt { prompt_ref } => {
            ("prompt".to_string(), prompt_ref.clone())
        }
        cadence_models::TaskRef::Command { command_ref, .. } => {
            ("command".to_string(), command_ref.clone())
        }
        cadence_models::TaskRef::Pipeline { pipeline_ref } => {
            ("pipeline".to_string(), pipeline_ref.clone())
        }
    }
}

/// Build a TaskRef from task_type and task_ref strings.
fn build_task_ref(task_type: &str, task_ref: &str) -> Result<cadence_models::TaskRef, String> {
    match task_type {
        "skill" => Ok(cadence_models::TaskRef::Skill {
            skill_ref: task_ref.to_string(),
            config: None,
        }),
        "prompt" => Ok(cadence_models::TaskRef::Prompt {
            prompt_ref: task_ref.to_string(),
        }),
        "command" => Ok(cadence_models::TaskRef::Command {
            command_ref: task_ref.to_string(),
            working_dir: None,
            shell: "/bin/bash".to_string(),
        }),
        "pipeline" => Ok(cadence_models::TaskRef::Pipeline {
            pipeline_ref: task_ref.to_string(),
        }),
        other => Err(format!("Unknown task type: {}", other)),
    }
}

/// Parse a model string into a ClaudeModel.
fn parse_model(s: &str) -> Option<cadence_models::ClaudeModel> {
    match s.to_lowercase().as_str() {
        "sonnet" => Some(cadence_models::ClaudeModel::Sonnet),
        "opus" => Some(cadence_models::ClaudeModel::Opus),
        "haiku" => Some(cadence_models::ClaudeModel::Haiku),
        _ => None,
    }
}

/// Parse a mode string into an ExecMode.
fn parse_mode(s: &str) -> Option<cadence_models::ExecMode> {
    match s.to_lowercase().as_str() {
        "headless" => Some(cadence_models::ExecMode::Headless),
        "terminal" => Some(cadence_models::ExecMode::Terminal),
        _ => None,
    }
}

/// Convert a JobDefinition to a JobView for the frontend.
fn job_to_view(job: &cadence_models::JobDefinition, project_id: &str, project_path: &std::path::Path) -> JobView {
    let (task_type, task_ref) = extract_task_info(&job.task);
    let model_str = job.model.map(|m| m.cli_value().to_string());
    let mode_str = job.mode.map(|m| m.to_string()).unwrap_or_else(|| "headless".to_string());

    // Try to load last run from history
    let log_dir = project_path.join(".cadence").join("logs");
    let last_run = cadence_logger::query::job_history(&log_dir, &job.id, 1)
        .ok()
        .and_then(|results| results.into_iter().next())
        .map(|r| {
            let duration_str = r.duration_ms
                .map(|ms| format!("{}ms", ms))
                .unwrap_or_else(|| "-".to_string());
            LastRunView {
                status: r.status.to_string(),
                ts: r.started_at.timestamp_millis(),
                duration: duration_str,
                output: r.stdout_path.unwrap_or_default(),
            }
        });

    JobView {
        id: job.id.clone(),
        name: job.name.clone(),
        description: job.description.clone(),
        enabled: job.enabled,
        cron: job.cron.clone(),
        task_type,
        task_ref,
        model: model_str,
        mode: mode_str,
        project: project_id.to_string(),
        last_run,
    }
}

/// List all jobs for a project.
#[tauri::command]
pub async fn list_jobs(
    project_id: String,
    _state: State<'_, AppState>,
) -> Result<Vec<JobView>, String> {
    tracing::info!("Listing jobs for project: {}", project_id);
    let project_path = find_project_path(&project_id)?;
    let jobs = cadence_config::list_jobs(&project_path)
        .map_err(|e| e.to_string())?;

    let views = jobs.iter()
        .map(|j| job_to_view(j, &project_id, &project_path))
        .collect();
    Ok(views)
}

/// Get a single job by ID.
#[tauri::command]
pub async fn get_job(
    job_id: String,
    _state: State<'_, AppState>,
) -> Result<Option<JobView>, String> {
    tracing::info!("Getting job: {}", job_id);

    // Search across all projects for this job
    let projects = cadence_config::load_project_registry()
        .map_err(|e| e.to_string())?;

    for p in &projects {
        let project_path = std::path::PathBuf::from(&p.path);
        if let Ok(job) = cadence_config::load_job(&project_path, &job_id) {
            return Ok(Some(job_to_view(&job, &p.id, &project_path)));
        }
    }
    Ok(None)
}

/// Create a new job.
#[tauri::command]
pub async fn create_job(
    request: CreateJobRequest,
    _state: State<'_, AppState>,
) -> Result<JobView, String> {
    tracing::info!("Creating job: {}", request.name);
    let project_path = find_project_path(&request.project)?;

    let task = build_task_ref(&request.task_type, &request.task_ref)?;
    let model = request.model.as_deref().and_then(parse_model);
    let mode = request.mode.as_deref().and_then(parse_mode);

    let job_id = uuid::Uuid::new_v4().to_string();
    let job = cadence_models::JobDefinition {
        id: job_id,
        name: request.name,
        description: request.description.unwrap_or_default(),
        enabled: true,
        cron: request.cron,
        task,
        model,
        mode,
        timeout_seconds: 120,
        retry_count: 0,
        retry_delay_seconds: 30,
        notify_on: vec![],
        output: cadence_models::OutputConfig::default(),
    };

    cadence_config::save_job(&project_path, &job)
        .map_err(|e| e.to_string())?;

    Ok(job_to_view(&job, &request.project, &project_path))
}

/// Update an existing job.
#[tauri::command]
pub async fn update_job(
    request: UpdateJobRequest,
    _state: State<'_, AppState>,
) -> Result<JobView, String> {
    tracing::info!("Updating job: {}", request.id);

    // Find which project owns this job
    let projects = cadence_config::load_project_registry()
        .map_err(|e| e.to_string())?;

    for p in &projects {
        let project_path = std::path::PathBuf::from(&p.path);
        if let Ok(mut job) = cadence_config::load_job(&project_path, &request.id) {
            if let Some(name) = request.name {
                job.name = name;
            }
            if let Some(description) = request.description {
                job.description = description;
            }
            if let Some(cron) = request.cron {
                job.cron = cron;
            }
            if let Some(ref model_str) = request.model {
                job.model = parse_model(model_str);
            }
            if let Some(ref mode_str) = request.mode {
                job.mode = parse_mode(mode_str);
            }
            if let Some(enabled) = request.enabled {
                job.enabled = enabled;
            }

            cadence_config::save_job(&project_path, &job)
                .map_err(|e| e.to_string())?;

            return Ok(job_to_view(&job, &p.id, &project_path));
        }
    }

    Err(format!("Job not found: {}", request.id))
}

/// Delete a job.
#[tauri::command]
pub async fn delete_job(
    job_id: String,
    _state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Deleting job: {}", job_id);

    let projects = cadence_config::load_project_registry()
        .map_err(|e| e.to_string())?;

    for p in &projects {
        let project_path = std::path::PathBuf::from(&p.path);
        if cadence_config::load_job(&project_path, &job_id).is_ok() {
            return cadence_config::delete_job(&project_path, &job_id)
                .map_err(|e| e.to_string());
        }
    }

    Err(format!("Job not found: {}", job_id))
}

/// Toggle a job's enabled state.
#[tauri::command]
pub async fn toggle_job(
    job_id: String,
    enabled: bool,
    _state: State<'_, AppState>,
) -> Result<JobView, String> {
    tracing::info!("Toggling job {} to enabled={}", job_id, enabled);

    let projects = cadence_config::load_project_registry()
        .map_err(|e| e.to_string())?;

    for p in &projects {
        let project_path = std::path::PathBuf::from(&p.path);
        if let Ok(mut job) = cadence_config::load_job(&project_path, &job_id) {
            job.enabled = enabled;
            cadence_config::save_job(&project_path, &job)
                .map_err(|e| e.to_string())?;
            return Ok(job_to_view(&job, &p.id, &project_path));
        }
    }

    Err(format!("Job not found: {}", job_id))
}

/// Run a job immediately (outside its cron schedule).
/// Executes the job directly via cadence-runner rather than through launchd,
/// so jobs can be tested without plist installation.
#[tauri::command]
pub async fn run_job_now(
    job_id: String,
    _state: State<'_, AppState>,
) -> Result<String, String> {
    tracing::info!("Running job now: {}", job_id);

    let projects = cadence_config::load_project_registry()
        .map_err(|e| e.to_string())?;

    for p in &projects {
        let project_path = std::path::PathBuf::from(&p.path);
        if cadence_config::load_job(&project_path, &job_id).is_ok() {
            let result = cadence_runner::execute::execute_job(
                &project_path,
                &job_id,
                false,  // not interactive
                false,  // not dry run
                false,  // not verbose
            )
            .await
            .map_err(|e| e.to_string())?;

            let output = result.stdout_path.clone().unwrap_or_default();
            let status = format!("{}", result.status);
            let duration = result.duration_ms.map(|ms| format!("{}ms", ms)).unwrap_or_default();

            return Ok(format!("{} ({}): {}", status, duration, output));
        }
    }

    Err(format!("Job not found: {}", job_id))
}
