use clap::Subcommand;

#[derive(Subcommand)]
pub enum ConfigAction {
    /// Print current global config
    Show,
    /// Set a config value
    Set {
        key: String,
        value: String,
    },
    /// Open global config in $EDITOR
    Edit,
}

pub async fn run(action: ConfigAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ConfigAction::Show => {
            let config = cadence_config::load_global_config()?;
            let yaml = serde_yaml::to_string(&config)?;
            println!("{}", yaml);
        }
        ConfigAction::Set { key, value } => {
            let mut config = cadence_config::load_global_config()?;
            match key.as_str() {
                "default_model" => {
                    config.default_model = serde_yaml::from_str(&value)?;
                }
                "default_mode" => {
                    config.default_mode = serde_yaml::from_str(&value)?;
                }
                "terminal_app" => {
                    config.terminal_app = serde_yaml::from_str(&value)?;
                }
                "claude_binary" => {
                    config.claude_binary = if value == "null" || value == "auto" {
                        None
                    } else {
                        Some(value.clone())
                    };
                }
                "log_retention_days" => {
                    config.log_retention_days = value.parse()?;
                }
                "max_concurrent_jobs" => {
                    config.max_concurrent_jobs = value.parse()?;
                }
                "notification_method" => {
                    config.notification_method = serde_yaml::from_str(&value)?;
                }
                _ => {
                    return Err(format!("Unknown config key: {}", key).into());
                }
            }
            cadence_config::save_global_config(&config)?;
            println!("Set {} = {}", key, value);
        }
        ConfigAction::Edit => {
            let config_path = cadence_config::cadence_home().join("config.yaml");
            if !config_path.exists() {
                // Ensure default config exists
                let _ = cadence_config::load_global_config()?;
            }
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vi".to_string());
            let status = std::process::Command::new(&editor)
                .arg(&config_path)
                .status()?;
            if status.success() {
                // Validate the edited config
                match cadence_config::load_global_config() {
                    Ok(_) => println!("Config updated"),
                    Err(e) => eprintln!("Warning: Config may be invalid: {}", e),
                }
            }
        }
    }
    Ok(())
}
