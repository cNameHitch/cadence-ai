use serde::{Deserialize, Serialize};
use tauri::State;
use crate::state::AppState;
use crate::commands::find_project_path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub steps: Vec<PipelineStepView>,
    pub on_failure: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineStepView {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub task_type: String,
    #[serde(rename = "ref")]
    pub task_ref: String,
    pub model: Option<String>,
    pub pass_output: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePipelineRequest {
    pub name: String,
    pub description: Option<String>,
    pub steps: Vec<PipelineStepView>,
    pub on_failure: Option<String>,
    pub project: String,
}

/// Convert a PipelineDefinition to a PipelineView for the frontend.
fn pipeline_to_view(pipeline: &cadence_models::PipelineDefinition) -> PipelineView {
    let steps = pipeline.steps.iter().map(|s| {
        PipelineStepView {
            id: s.id.clone(),
            name: s.name.clone(),
            task_type: s.task_type.to_string(),
            task_ref: s.task_ref.clone(),
            model: s.model.map(|m| m.cli_value().to_string()),
            pass_output: s.pass_output_to_next,
        }
    }).collect();

    let on_failure = match pipeline.on_failure {
        cadence_models::FailureStrategy::Stop => "stop",
        cadence_models::FailureStrategy::Skip => "skip",
        cadence_models::FailureStrategy::Retry => "retry",
    };

    PipelineView {
        id: pipeline.id.clone(),
        name: pipeline.name.clone(),
        description: pipeline.description.clone(),
        steps,
        on_failure: on_failure.to_string(),
    }
}

/// Parse a StepTaskType from a string.
fn parse_step_task_type(s: &str) -> Result<cadence_models::StepTaskType, String> {
    match s.to_lowercase().as_str() {
        "skill" => Ok(cadence_models::StepTaskType::Skill),
        "prompt" => Ok(cadence_models::StepTaskType::Prompt),
        "command" => Ok(cadence_models::StepTaskType::Command),
        other => Err(format!("Unknown step task type: {}", other)),
    }
}

/// Parse a FailureStrategy from a string.
fn parse_failure_strategy(s: &str) -> cadence_models::FailureStrategy {
    match s.to_lowercase().as_str() {
        "skip" => cadence_models::FailureStrategy::Skip,
        "retry" => cadence_models::FailureStrategy::Retry,
        _ => cadence_models::FailureStrategy::Stop,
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

/// List all pipelines for a project.
#[tauri::command]
pub async fn list_pipelines(
    project_id: String,
    _state: State<'_, AppState>,
) -> Result<Vec<PipelineView>, String> {
    tracing::info!("Listing pipelines for project: {}", project_id);
    let project_path = find_project_path(&project_id)?;
    let pipelines = cadence_config::list_pipelines(&project_path)
        .map_err(|e| e.to_string())?;

    let views = pipelines.iter().map(pipeline_to_view).collect();
    Ok(views)
}

/// Get a single pipeline by ID.
#[tauri::command]
pub async fn get_pipeline(
    pipeline_id: String,
    _state: State<'_, AppState>,
) -> Result<Option<PipelineView>, String> {
    tracing::info!("Getting pipeline: {}", pipeline_id);

    let projects = cadence_config::load_project_registry()
        .map_err(|e| e.to_string())?;

    for p in &projects {
        let project_path = std::path::PathBuf::from(&p.path);
        if let Ok(pipeline) = cadence_config::load_pipeline(&project_path, &pipeline_id) {
            return Ok(Some(pipeline_to_view(&pipeline)));
        }
    }
    Ok(None)
}

/// Create a new pipeline.
#[tauri::command]
pub async fn create_pipeline(
    request: CreatePipelineRequest,
    _state: State<'_, AppState>,
) -> Result<PipelineView, String> {
    tracing::info!("Creating pipeline: {}", request.name);
    let project_path = find_project_path(&request.project)?;

    let steps: Result<Vec<cadence_models::PipelineStep>, String> = request.steps.iter().map(|s| {
        let task_type = parse_step_task_type(&s.task_type)?;
        Ok(cadence_models::PipelineStep {
            id: s.id.clone(),
            name: s.name.clone(),
            task_type,
            task_ref: s.task_ref.clone(),
            model: s.model.as_deref().and_then(parse_model),
            config: None,
            pass_output_to_next: s.pass_output,
        })
    }).collect();
    let steps = steps?;

    let on_failure = request.on_failure
        .as_deref()
        .map(parse_failure_strategy)
        .unwrap_or(cadence_models::FailureStrategy::Stop);

    let pipeline_id = uuid::Uuid::new_v4().to_string();
    let pipeline = cadence_models::PipelineDefinition {
        id: pipeline_id,
        name: request.name,
        description: request.description.unwrap_or_default(),
        steps,
        on_failure,
        output: cadence_models::OutputConfig::default(),
    };

    cadence_config::save_pipeline(&project_path, &pipeline)
        .map_err(|e| e.to_string())?;

    Ok(pipeline_to_view(&pipeline))
}

/// Delete a pipeline.
#[tauri::command]
pub async fn delete_pipeline(
    pipeline_id: String,
    _state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Deleting pipeline: {}", pipeline_id);

    let projects = cadence_config::load_project_registry()
        .map_err(|e| e.to_string())?;

    for p in &projects {
        let project_path = std::path::PathBuf::from(&p.path);
        let pipeline_file = project_path.join(".cadence").join("pipelines")
            .join(format!("{}.pipeline.yaml", pipeline_id));
        if pipeline_file.exists() {
            std::fs::remove_file(&pipeline_file)
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
    }

    Err(format!("Pipeline not found: {}", pipeline_id))
}

/// Run a pipeline immediately by creating a temporary job that references it.
/// Executes directly via cadence-runner rather than through launchd.
#[tauri::command]
pub async fn run_pipeline_now(
    pipeline_id: String,
    _state: State<'_, AppState>,
) -> Result<String, String> {
    tracing::info!("Running pipeline now: {}", pipeline_id);

    let projects = cadence_config::load_project_registry()
        .map_err(|e| e.to_string())?;

    for p in &projects {
        let project_path = std::path::PathBuf::from(&p.path);
        if cadence_config::load_pipeline(&project_path, &pipeline_id).is_ok() {
            // Create a temporary job that references this pipeline
            let temp_job_id = format!("_pipeline_run_{}", pipeline_id);
            let temp_job = cadence_models::JobDefinition {
                id: temp_job_id.clone(),
                name: format!("Pipeline: {}", pipeline_id),
                description: String::new(),
                enabled: true,
                cron: "0 0 * * *".to_string(), // doesn't matter for immediate run
                task: cadence_models::TaskRef::Pipeline {
                    pipeline_ref: pipeline_id.clone(),
                },
                model: None,
                mode: None,
                timeout_seconds: 300,
                retry_count: 0,
                retry_delay_seconds: 0,
                notify_on: vec![],
                output: cadence_models::OutputConfig::default(),
            };

            // Save temp job, execute, then clean up
            cadence_config::save_job(&project_path, &temp_job)
                .map_err(|e| e.to_string())?;

            let result = cadence_runner::execute::execute_job(
                &project_path,
                &temp_job_id,
                false,
                false,
                false,
            )
            .await;

            // Clean up temp job
            let _ = cadence_config::delete_job(&project_path, &temp_job_id);

            let result = result.map_err(|e| e.to_string())?;
            let status = format!("{}", result.status);
            let duration = result.duration_ms.map(|ms| format!("{}ms", ms)).unwrap_or_default();
            let output = result.stdout_path.unwrap_or_default();

            return Ok(format!("{} ({}): {}", status, duration, output));
        }
    }

    Err(format!("Pipeline not found: {}", pipeline_id))
}
