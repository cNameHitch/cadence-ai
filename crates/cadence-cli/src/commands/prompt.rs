use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum PromptAction {
    /// List prompts
    List {
        #[arg(long)]
        project: Option<String>,
    },
    /// Add a prompt file to a project or global library
    Add {
        /// Path to prompt file (.md)
        path: PathBuf,
        #[arg(long)]
        project: Option<String>,
        /// Add to global library instead of project
        #[arg(long)]
        global: bool,
    },
}

pub async fn run(action: PromptAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        PromptAction::List { project } => {
            if let Some(ref p) = project {
                let projects = cadence_config::load_project_registry()?;
                let proj = projects.iter().find(|proj| proj.id == *p)
                    .ok_or_else(|| format!("Project '{}' not found", p))?;
                let project_path = PathBuf::from(&proj.path);
                let prompts = cadence_project::library::list_prompts(&project_path)?;
                let rows: Vec<Vec<String>> = prompts.iter().map(|s| vec![
                    s.id.clone(),
                    format!("{:?}", s.scope),
                    s.path.display().to_string(),
                ]).collect();
                crate::output::print_table(&["ID", "SCOPE", "PATH"], &rows);
            } else {
                println!("Specify --project <ID> to list prompts");
            }
        }
        PromptAction::Add { path, project, global } => {
            if !path.exists() {
                return Err(format!("Prompt file '{}' does not exist", path.display()).into());
            }
            let file_name = path.file_name()
                .ok_or_else(|| "Invalid path")?
                .to_string_lossy()
                .to_string();

            let dest = if global {
                let dest_dir = cadence_config::cadence_home().join("global").join("prompts");
                std::fs::create_dir_all(&dest_dir)?;
                dest_dir.join(&file_name)
            } else {
                let project_id = project.ok_or_else(|| "Specify --project or --global")?;
                let projects = cadence_config::load_project_registry()?;
                let proj = projects.iter().find(|p| p.id == project_id)
                    .ok_or_else(|| format!("Project '{}' not found", project_id))?;
                let dest_dir = PathBuf::from(&proj.path).join(".cadence").join("prompts");
                std::fs::create_dir_all(&dest_dir)?;
                dest_dir.join(&file_name)
            };

            std::fs::copy(&path, &dest)?;
            println!("Added prompt '{}' to {}", file_name, dest.display());
        }
    }
    Ok(())
}
