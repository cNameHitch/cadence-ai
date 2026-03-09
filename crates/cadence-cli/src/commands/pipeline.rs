use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum PipelineAction {
    /// List pipelines
    List {
        #[arg(long)]
        project: Option<String>,
    },
    /// Execute a pipeline immediately
    Run {
        pipeline_id: String,
        #[arg(long)]
        project: String,
    },
    /// Show pipeline details
    Show {
        pipeline_id: String,
        #[arg(long)]
        project: String,
    },
    /// Dry-run a pipeline (print steps without executing)
    Test {
        pipeline_id: String,
        #[arg(long)]
        project: String,
    },
}

pub async fn run(action: PipelineAction, _format: &crate::output::OutputFormat) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        PipelineAction::List { project } => {
            let projects = cadence_config::load_project_registry()?;
            let filter_projects: Vec<_> = if let Some(ref p) = project {
                projects.into_iter().filter(|proj| proj.id == *p).collect()
            } else {
                projects
            };

            let mut rows = Vec::new();
            for proj in &filter_projects {
                let project_path = PathBuf::from(&proj.path);
                let pipelines = cadence_config::list_pipelines(&project_path).unwrap_or_default();
                for pipeline in &pipelines {
                    rows.push(vec![
                        proj.id.clone(),
                        pipeline.id.clone(),
                        pipeline.name.clone(),
                        format!("{} steps", pipeline.steps.len()),
                        format!("{:?}", pipeline.on_failure),
                    ]);
                }
            }

            crate::output::print_table(
                &["PROJECT", "ID", "NAME", "STEPS", "ON FAILURE"],
                &rows,
            );
        }
        PipelineAction::Run { pipeline_id, project } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let project_path = PathBuf::from(&proj.path);

            println!("Running pipeline: {} ...", pipeline_id);

            let pipeline = cadence_config::load_pipeline(&project_path, &pipeline_id)?;
            let global_config = cadence_config::load_global_config()?;
            let project_config = cadence_config::load_project_config(&project_path)?;

            let resolved = cadence_config::resolve::resolve_job_config(
                &global_config,
                &project_config,
                // Create a dummy job for resolution
                &cadence_models::JobDefinition {
                    id: pipeline_id.clone(),
                    name: pipeline.name.clone(),
                    description: String::new(),
                    enabled: true,
                    cron: "* * * * *".to_string(),
                    task: cadence_models::TaskRef::Pipeline { pipeline_ref: pipeline_id.clone() },
                    model: None,
                    mode: None,
                    timeout_seconds: 120,
                    retry_count: 0,
                    retry_delay_seconds: 30,
                    notify_on: vec![],
                    output: cadence_models::OutputConfig::default(),
                },
            )?;

            println!("Pipeline configuration resolved. Model: {}", resolved.model);
            println!("  Steps: {}", pipeline.steps.len());
            for (i, step) in pipeline.steps.iter().enumerate() {
                let model_str = step.model.map(|m| m.display_name().to_string()).unwrap_or_else(|| "default".to_string());
                println!("  {}. {} ({} -> {})", i + 1, step.name, step.task_type, model_str);
            }
        }
        PipelineAction::Show { pipeline_id, project } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let project_path = PathBuf::from(&proj.path);

            let pipeline = cadence_config::load_pipeline(&project_path, &pipeline_id)?;
            println!("Pipeline: {} ({})", pipeline.name, pipeline.id);
            println!("Description: {}", pipeline.description);
            println!("On failure: {:?}", pipeline.on_failure);
            println!("Steps ({}):", pipeline.steps.len());
            for (i, step) in pipeline.steps.iter().enumerate() {
                let model = step.model.map(|m| m.display_name().to_string()).unwrap_or_else(|| "inherit".to_string());
                let chain = if step.pass_output_to_next { " -> next" } else { "" };
                println!("  {}. {} [{}] model={}{}", i + 1, step.name, step.task_type, model, chain);
                println!("     ref: {}", step.task_ref);
            }
        }
        PipelineAction::Test { pipeline_id, project } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let project_path = PathBuf::from(&proj.path);

            let pipeline = cadence_config::load_pipeline(&project_path, &pipeline_id)?;
            let global_config = cadence_config::load_global_config()?;
            let project_config = cadence_config::load_project_config(&project_path)?;

            println!("=== Pipeline Dry Run: {} ===", pipeline.name);
            println!("ID: {}", pipeline.id);
            println!("On failure: {:?}", pipeline.on_failure);
            println!();

            let default_model = project_config.default_model.unwrap_or(global_config.default_model);

            for (i, step) in pipeline.steps.iter().enumerate() {
                let model = step.model.unwrap_or(default_model);
                let chain = if step.pass_output_to_next { " -> pipes to next" } else { "" };
                println!("Step {} of {}:", i + 1, pipeline.steps.len());
                println!("  Name: {}", step.name);
                println!("  Type: {}", step.task_type);
                println!("  Ref: {}", step.task_ref);
                println!("  Model: {}", model.display_name());
                println!("  Output chaining: {}{}", step.pass_output_to_next, chain);
                if let Some(ref config) = step.config {
                    println!("  Config: {:?}", config);
                }
                println!();
            }
            println!("=== End Dry Run (no steps executed) ===");
        }
    }
    Ok(())
}
