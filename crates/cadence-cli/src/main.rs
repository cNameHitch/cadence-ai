use clap::{Parser, Subcommand};

mod commands;
mod output;

#[derive(Parser)]
#[command(name = "cadence", about = "Cadence AI — Intelligent Task Scheduling & Automation")]
#[command(version = "1.0.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Output format
    #[arg(long, global = true, default_value = "table")]
    format: output::OutputFormat,
}

#[derive(Subcommand)]
enum Commands {
    /// Manage projects
    Project {
        #[command(subcommand)]
        action: commands::project::ProjectAction,
    },
    /// Manage scheduled jobs
    Job {
        #[command(subcommand)]
        action: commands::job::JobAction,
    },
    /// Manage pipelines
    Pipeline {
        #[command(subcommand)]
        action: commands::pipeline::PipelineAction,
    },
    /// Manage skills
    Skill {
        #[command(subcommand)]
        action: commands::skill::SkillAction,
    },
    /// Manage prompts
    Prompt {
        #[command(subcommand)]
        action: commands::prompt::PromptAction,
    },
    /// Manage macOS launchd agents
    Launchd {
        #[command(subcommand)]
        action: commands::launchd::LaunchdAction,
    },
    /// View execution logs
    Logs {
        #[command(subcommand)]
        action: commands::logs::LogsAction,
    },
    /// View/edit global configuration
    Config {
        #[command(subcommand)]
        action: commands::config::ConfigAction,
    },
}

#[tokio::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("cadence=info".parse().unwrap())
        )
        .with_target(false)
        .init();

    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Project { action } => commands::project::run(action).await,
        Commands::Job { action } => commands::job::run(action, &cli.format).await,
        Commands::Pipeline { action } => commands::pipeline::run(action, &cli.format).await,
        Commands::Skill { action } => commands::skill::run(action).await,
        Commands::Prompt { action } => commands::prompt::run(action).await,
        Commands::Launchd { action } => commands::launchd::run(action).await,
        Commands::Logs { action } => commands::logs::run(action).await,
        Commands::Config { action } => commands::config::run(action).await,
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
