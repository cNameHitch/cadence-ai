use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum SkillAction {
    /// List skills
    List {
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        global: bool,
    },
    /// Copy a skill directory into a project or global library
    Add {
        /// Path to skill directory
        path: PathBuf,
        #[arg(long)]
        project: Option<String>,
        /// Add to global library instead of project
        #[arg(long)]
        global: bool,
    },
}

pub async fn run(action: SkillAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        SkillAction::List { project, global: _ } => {
            let projects = cadence_config::load_project_registry()?;
            if let Some(ref p) = project {
                let proj = projects.iter().find(|proj| proj.id == *p)
                    .ok_or_else(|| format!("Project '{}' not found", p))?;
                let project_path = PathBuf::from(&proj.path);
                let skills = cadence_project::library::list_skills(&project_path)?;
                let rows: Vec<Vec<String>> = skills.iter().map(|s| vec![
                    s.id.clone(),
                    s.name.clone(),
                    format!("{:?}", s.scope),
                    s.description.clone().unwrap_or_default(),
                ]).collect();
                crate::output::print_table(&["ID", "NAME", "SCOPE", "DESCRIPTION"], &rows);
            } else {
                println!("Specify --project <ID> to list project skills");
            }
        }
        SkillAction::Add { path, project, global } => {
            if !path.exists() {
                return Err(format!("Skill path '{}' does not exist", path.display()).into());
            }
            let skill_name = path.file_name()
                .ok_or_else(|| "Invalid path")?
                .to_string_lossy()
                .to_string();

            let dest_dir = if global {
                cadence_config::cadence_home().join("global").join("skills").join(&skill_name)
            } else {
                let project_id = project.ok_or_else(|| "Specify --project or --global")?;
                let projects = cadence_config::load_project_registry()?;
                let proj = projects.iter().find(|p| p.id == project_id)
                    .ok_or_else(|| format!("Project '{}' not found", project_id))?;
                PathBuf::from(&proj.path).join(".cadence").join("skills").join(&skill_name)
            };

            // Copy recursively
            fn copy_dir_recursive(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
                std::fs::create_dir_all(dst)?;
                for entry in std::fs::read_dir(src)? {
                    let entry = entry?;
                    let ty = entry.file_type()?;
                    let dest_path = dst.join(entry.file_name());
                    if ty.is_dir() {
                        copy_dir_recursive(&entry.path(), &dest_path)?;
                    } else {
                        std::fs::copy(entry.path(), dest_path)?;
                    }
                }
                Ok(())
            }

            copy_dir_recursive(&path, &dest_dir)?;
            println!("Added skill '{}' to {}", skill_name, dest_dir.display());
        }
    }
    Ok(())
}
