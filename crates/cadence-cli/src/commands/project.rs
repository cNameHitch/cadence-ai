use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum ProjectAction {
    /// Register a directory as a Cadence project
    Add { path: PathBuf },
    /// List all registered projects
    List,
    /// Unregister a project
    Remove { id: String },
    /// Initialize .cadence/ in a directory
    Init {
        path: PathBuf,
        #[arg(long)]
        name: String,
    },
}

pub async fn run(action: ProjectAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ProjectAction::Add { path } => {
            let project = cadence_project::registry::register_project(&path)?;
            println!("Registered project: {} ({})", project.name, project.path);
        }
        ProjectAction::List => {
            let projects = cadence_project::registry::list_projects()?;
            if projects.is_empty() {
                println!("No projects registered. Use 'cadence project add <PATH>' to register one.");
                return Ok(());
            }
            crate::output::print_table(
                &["ID", "NAME", "PATH"],
                &projects.iter().map(|p| vec![
                    p.id.clone(),
                    p.name.clone(),
                    p.path.clone(),
                ]).collect::<Vec<_>>(),
            );
        }
        ProjectAction::Remove { id } => {
            cadence_project::registry::unregister_project(&id)?;
            println!("Unregistered project: {}", id);
        }
        ProjectAction::Init { path, name } => {
            cadence_project::init::init_project(&path, &name)?;
            println!("Initialized .cadence/ in {}", path.display());
        }
    }
    Ok(())
}
