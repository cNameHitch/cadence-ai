use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum LogsAction {
    /// Show recent execution history
    Show {
        job_id: String,
        #[arg(long)]
        project: String,
        #[arg(long, default_value = "10")]
        limit: usize,
    },
    /// Tail a job's log
    Tail {
        job_id: String,
        #[arg(long)]
        project: String,
        #[arg(short, default_value = "20")]
        n: usize,
    },
    /// Enforce log retention
    Clean {
        #[arg(long, default_value = "30")]
        days: u32,
    },
    /// Search across all logs
    Search {
        /// Search query string
        query: String,
        #[arg(long)]
        project: Option<String>,
        #[arg(long, default_value = "20")]
        limit: usize,
    },
}

pub async fn run(action: LogsAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        LogsAction::Show { job_id, project, limit } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let log_dir = PathBuf::from(&proj.path).join(".cadence").join("logs");

            let history = cadence_logger::query_job_history(&log_dir, &job_id, limit)?;
            if history.is_empty() {
                println!("No execution history for job '{}'", job_id);
                return Ok(());
            }

            let rows: Vec<Vec<String>> = history.iter().map(|r| {
                let duration = r.duration_ms.map(|ms| format!("{}ms", ms)).unwrap_or_else(|| "\u{2014}".to_string());
                vec![
                    r.started_at.format("%Y-%m-%d %H:%M").to_string(),
                    format!("{}", r.status),
                    duration,
                    format!("#{}", r.attempt),
                    r.error_message.clone().unwrap_or_default(),
                ]
            }).collect();

            crate::output::print_table(&["TIME", "STATUS", "DURATION", "ATTEMPT", "ERROR"], &rows);
        }
        LogsAction::Tail { job_id, project, n } => {
            let projects = cadence_config::load_project_registry()?;
            let proj = projects.iter().find(|p| p.id == project)
                .ok_or_else(|| format!("Project '{}' not found", project))?;
            let log_dir = PathBuf::from(&proj.path).join(".cadence").join("logs");

            let lines = cadence_logger::tail_log(&log_dir, &job_id, n)?;
            for line in &lines {
                println!("{}", line);
            }
        }
        LogsAction::Clean { days } => {
            let projects = cadence_config::load_project_registry()?;
            let mut total_freed: u64 = 0;
            for proj in &projects {
                let log_dir = PathBuf::from(&proj.path).join(".cadence").join("logs");
                if log_dir.exists() {
                    let freed = cadence_logger::enforce_retention(&log_dir, days)?;
                    total_freed += freed;
                }
            }
            let freed_mb = total_freed as f64 / (1024.0 * 1024.0);
            println!("Cleaned logs older than {} days ({:.2} MB freed)", days, freed_mb);
        }
        LogsAction::Search { query, project, limit } => {
            let projects = cadence_config::load_project_registry()?;
            let filter_projects: Vec<_> = if let Some(ref p) = project {
                projects.into_iter().filter(|proj| proj.id == *p).collect()
            } else {
                projects
            };

            let mut matches_found = 0;
            for proj in &filter_projects {
                let log_dir = PathBuf::from(&proj.path).join(".cadence").join("logs");
                if !log_dir.exists() {
                    continue;
                }
                // Read all log files in the directory and search for the query
                let entries = std::fs::read_dir(&log_dir);
                if let Ok(entries) = entries {
                    for entry in entries.flatten() {
                        if matches_found >= limit {
                            break;
                        }
                        let path = entry.path();
                        if !path.is_file() {
                            continue;
                        }
                        let file_name = path.file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        if let Ok(contents) = std::fs::read_to_string(&path) {
                            for line in contents.lines() {
                                if matches_found >= limit {
                                    break;
                                }
                                if line.contains(&query) {
                                    println!("[{}] {}: {}", proj.id, file_name, line);
                                    matches_found += 1;
                                }
                            }
                        }
                    }
                }
            }
            if matches_found == 0 {
                println!("No matches found for '{}'", query);
            }
        }
    }
    Ok(())
}
