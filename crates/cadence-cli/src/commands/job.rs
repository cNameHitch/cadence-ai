use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum JobAction {
    /// List jobs
    List {
        #[arg(long)]
        project: Option<String>,
    },
    /// Create job from YAML file
    Create {
        #[arg(long)]
        file: PathBuf,
        #[arg(long)]
        project: String,
    },
    /// Enable a job
    Enable {
        job_id: String,
        #[arg(long)]
        project: String,
    },
    /// Disable a job
    Disable {
        job_id: String,
        #[arg(long)]
        project: String,
    },
    /// Execute a job immediately
    Run {
        job_id: String,
        #[arg(long)]
        project: String,
    },
    /// Delete a job
    Delete {
        job_id: String,
        #[arg(long)]
        project: String,
    },
    /// Show job details
    Show {
        job_id: String,
        #[arg(long)]
        project: String,
    },
    /// Edit a job in $EDITOR
    Edit {
        job_id: String,
        #[arg(long)]
        project: String,
    },
}

pub async fn run(action: JobAction, format: &crate::output::OutputFormat) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        JobAction::List { project } => {
            let projects = cadence_config::load_project_registry()?;
            let mut all_rows = Vec::new();

            let filter_projects: Vec<_> = if let Some(ref p) = project {
                projects.into_iter().filter(|proj| proj.id == *p).collect()
            } else {
                projects
            };

            for proj in &filter_projects {
                let project_path = PathBuf::from(&proj.path);
                let jobs = cadence_config::list_jobs(&project_path).unwrap_or_default();
                for job in &jobs {
                    let schedule = cadence_cron::parse(&job.cron)
                        .map(|s| cadence_cron::short_label(&s))
                        .unwrap_or_else(|_| job.cron.clone());

                    let next_run = cadence_cron::parse(&job.cron)
                        .ok()
                        .and_then(|s| cadence_cron::next_run(&s, &chrono::Utc::now()))
                        .map(|dt| {
                            let diff = dt - chrono::Utc::now();
                            let hours = diff.num_hours();
                            let mins = diff.num_minutes() % 60;
                            if hours > 0 { format!("in {}h {}m", hours, mins) }
                            else { format!("in {}m", mins) }
                        })
                        .unwrap_or_else(|| "\u{2014}".to_string());

                    let status = if job.enabled { "\u{25cf} active" } else { "\u{25cb} disabled" };
                    let model = job.model.map(|m| m.cli_value().to_string()).unwrap_or_else(|| "default".to_string());

                    all_rows.push(vec![
                        proj.id.clone(),
                        job.id.clone(),
                        status.to_string(),
                        schedule,
                        next_run,
                        model,
                    ]);
                }
            }

            match format {
                crate::output::OutputFormat::Table => {
                    crate::output::print_table(
                        &["PROJECT", "JOB", "STATUS", "SCHEDULE", "NEXT RUN", "MODEL"],
                        &all_rows,
                    );
                }
                crate::output::OutputFormat::Json => {
                    // Serialize as JSON
                    let json_rows: Vec<serde_json::Value> = all_rows.iter().map(|row| {
                        serde_json::json!({
                            "project": row[0],
                            "job": row[1],
                            "status": row[2],
                            "schedule": row[3],
                            "next_run": row[4],
                            "model": row[5],
                        })
                    }).collect();
                    println!("{}", serde_json::to_string_pretty(&json_rows)?);
                }
            }
        }
        JobAction::Create { file, project } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let project_path = PathBuf::from(&proj.path);

            let contents = std::fs::read_to_string(&file)?;
            let job: cadence_models::JobDefinition = serde_yaml::from_str(&contents)?;

            // Validate
            let errors = cadence_config::validate::validate_job(&job);
            let has_errors = errors.iter().any(|e| e.severity == cadence_config::Severity::Error);
            for err in &errors {
                match err.severity {
                    cadence_config::Severity::Error => eprintln!("ERROR: [{}] {}", err.field, err.message),
                    cadence_config::Severity::Warning => eprintln!("WARN: [{}] {}", err.field, err.message),
                }
            }
            if has_errors {
                return Err("Job validation failed".into());
            }

            cadence_config::save_job(&project_path, &job)?;
            println!("Created job: {}", job.id);

            // Sync launchd
            if job.enabled {
                let global_config = cadence_config::load_global_config()?;
                let runner_path = cadence_config::cadence_home().join("bin").join("cadence-runner");
                let project_config = cadence_config::load_project_config(&project_path)?;
                match cadence_launchd::write_plist(&job, &project_path, &project, &runner_path, &global_config.launchd, &project_config.env) {
                    Ok(plist_path) => {
                        let _ = cadence_launchd::load_agent(&plist_path);
                        println!("Plist written and loaded");
                    }
                    Err(e) => eprintln!("Warning: Failed to create plist: {}", e),
                }
            }
        }
        JobAction::Enable { job_id, project } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let project_path = PathBuf::from(&proj.path);

            let mut job = cadence_config::load_job(&project_path, &job_id)?;
            job.enabled = true;
            cadence_config::save_job(&project_path, &job)?;
            println!("Enabled job: {}", job_id);
        }
        JobAction::Disable { job_id, project } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let project_path = PathBuf::from(&proj.path);

            let mut job = cadence_config::load_job(&project_path, &job_id)?;
            job.enabled = false;
            cadence_config::save_job(&project_path, &job)?;
            println!("Disabled job: {}", job_id);
        }
        JobAction::Run { job_id, project } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let project_path = PathBuf::from(&proj.path);

            println!("Running job: {} ...", job_id);
            match cadence_runner::execute::execute_job(&project_path, &job_id, false, false, false).await {
                Ok(result) => {
                    println!("Job completed: {} ({}ms)", result.status, result.duration_ms.unwrap_or(0));
                }
                Err(e) => {
                    eprintln!("Job failed: {}", e);
                    return Err(e.into());
                }
            }
        }
        JobAction::Delete { job_id, project } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let project_path = PathBuf::from(&proj.path);

            // Remove plist
            let global_config = cadence_config::load_global_config()?;
            let label = cadence_launchd::label_for_job(&global_config.launchd.label_prefix, &project, &job_id);
            let plist_dir = PathBuf::from(cadence_config::resolve::expand_tilde(&global_config.launchd.plist_dir));
            let plist_path = plist_dir.join(format!("{}.plist", label));
            if plist_path.exists() {
                let _ = cadence_launchd::remove_agent(&plist_path);
            }

            cadence_config::delete_job(&project_path, &job_id)?;
            println!("Deleted job: {}", job_id);
        }
        JobAction::Show { job_id, project } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let project_path = PathBuf::from(&proj.path);

            let job = cadence_config::load_job(&project_path, &job_id)?;
            println!("Job: {} ({})", job.name, job.id);
            println!("Description: {}", job.description);
            println!("Enabled: {}", job.enabled);
            println!("Cron: {}", job.cron);
            if let Ok(schedule) = cadence_cron::parse(&job.cron) {
                println!("Schedule: {}", cadence_cron::describe(&schedule));
                if let Some(next) = cadence_cron::next_run(&schedule, &chrono::Utc::now()) {
                    println!("Next run: {}", next);
                }
            }
            println!("Model: {:?}", job.model);
            println!("Mode: {:?}", job.mode);
            println!("Timeout: {}s", job.timeout_seconds);
            println!("Retry: {} (delay: {}s)", job.retry_count, job.retry_delay_seconds);
            println!("Task: {:?}", job.task);
        }
        JobAction::Edit { job_id, project } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let project_path = PathBuf::from(&proj.path);
            let job_path = project_path.join(".cadence").join("jobs").join(format!("{}.job.yaml", job_id));
            if !job_path.exists() {
                return Err(format!("Job '{}' not found in project '{}'", job_id, project).into());
            }
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vi".to_string());
            let status = std::process::Command::new(&editor)
                .arg(&job_path)
                .status()?;
            if status.success() {
                // Re-validate
                let contents = std::fs::read_to_string(&job_path)?;
                let job: cadence_models::JobDefinition = serde_yaml::from_str(&contents)?;
                let errors = cadence_config::validate::validate_job(&job);
                for err in &errors {
                    match err.severity {
                        cadence_config::Severity::Error => eprintln!("ERROR: [{}] {}", err.field, err.message),
                        cadence_config::Severity::Warning => eprintln!("WARN: [{}] {}", err.field, err.message),
                    }
                }
                println!("Job '{}' updated", job_id);
            } else {
                eprintln!("Editor exited with error");
            }
        }
    }
    Ok(())
}
