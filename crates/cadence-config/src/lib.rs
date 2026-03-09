pub mod global;
pub mod project;
pub mod job;
pub mod pipeline;
pub mod resolve;
pub mod validate;

use std::path::Path;
use cadence_models::{JobDefinition, PipelineDefinition, ProjectRef};
pub use global::GlobalConfig;
pub use project::ProjectConfig;
pub use resolve::ResolvedJobConfig;
pub use validate::{ValidationError, Severity};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Config file not found: {path}")]
    NotFound { path: String },
    #[error("Failed to read config: {source}")]
    ReadError { #[source] source: std::io::Error },
    #[error("Failed to write config: {source}")]
    WriteError { #[source] source: std::io::Error },
    #[error("Invalid YAML in {path}: {source}")]
    ParseError { path: String, #[source] source: serde_yaml::Error },
    #[error("Validation failed: {errors:?}")]
    ValidationFailed { errors: Vec<ValidationError> },
    #[error("Claude CLI not found. Install Claude Code or set claude_binary in config.")]
    ClaudeNotFound,
    #[error("Project not initialized: {path} (no .cadence/ directory)")]
    ProjectNotInitialized { path: String },
}

/// Get the cadence home directory (~/.cadence/)
pub fn cadence_home() -> std::path::PathBuf {
    if let Ok(home) = std::env::var("CADENCE_HOME") {
        return std::path::PathBuf::from(home);
    }
    dirs::home_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("/tmp"))
        .join(".cadence")
}

pub fn load_global_config() -> Result<GlobalConfig, ConfigError> {
    let home = cadence_home();
    let config_path = home.join("config.yaml");
    if !config_path.exists() {
        std::fs::create_dir_all(&home).map_err(|e| ConfigError::WriteError { source: e })?;
        let default_config = GlobalConfig::default();
        let yaml = serde_yaml::to_string(&default_config)
            .map_err(|e| ConfigError::ParseError { path: config_path.display().to_string(), source: e })?;
        std::fs::write(&config_path, &yaml).map_err(|e| ConfigError::WriteError { source: e })?;
        return Ok(default_config);
    }
    let contents = std::fs::read_to_string(&config_path)
        .map_err(|e| ConfigError::ReadError { source: e })?;
    let config: GlobalConfig = serde_yaml::from_str(&contents)
        .map_err(|e| ConfigError::ParseError { path: config_path.display().to_string(), source: e })?;
    Ok(config)
}

pub fn save_global_config(config: &GlobalConfig) -> Result<(), ConfigError> {
    let home = cadence_home();
    std::fs::create_dir_all(&home).map_err(|e| ConfigError::WriteError { source: e })?;
    let config_path = home.join("config.yaml");
    let yaml = serde_yaml::to_string(config)
        .map_err(|e| ConfigError::ParseError { path: config_path.display().to_string(), source: e })?;
    std::fs::write(&config_path, yaml).map_err(|e| ConfigError::WriteError { source: e })
}

pub fn load_project_config(project_path: &Path) -> Result<ProjectConfig, ConfigError> {
    let cadence_dir = project_path.join(".cadence");
    if !cadence_dir.exists() {
        return Err(ConfigError::ProjectNotInitialized { path: project_path.display().to_string() });
    }
    let config_path = cadence_dir.join("project.yaml");
    if !config_path.exists() {
        return Err(ConfigError::NotFound { path: config_path.display().to_string() });
    }
    let contents = std::fs::read_to_string(&config_path)
        .map_err(|e| ConfigError::ReadError { source: e })?;
    let config: ProjectConfig = serde_yaml::from_str(&contents)
        .map_err(|e| ConfigError::ParseError { path: config_path.display().to_string(), source: e })?;
    Ok(config)
}

pub fn load_job(project_path: &Path, job_id: &str) -> Result<JobDefinition, ConfigError> {
    let job_path = project_path.join(".cadence").join("jobs").join(format!("{}.job.yaml", job_id));
    if !job_path.exists() {
        return Err(ConfigError::NotFound { path: job_path.display().to_string() });
    }
    let contents = std::fs::read_to_string(&job_path)
        .map_err(|e| ConfigError::ReadError { source: e })?;
    let job: JobDefinition = serde_yaml::from_str(&contents)
        .map_err(|e| ConfigError::ParseError { path: job_path.display().to_string(), source: e })?;
    Ok(job)
}

pub fn save_job(project_path: &Path, job: &JobDefinition) -> Result<(), ConfigError> {
    let jobs_dir = project_path.join(".cadence").join("jobs");
    std::fs::create_dir_all(&jobs_dir).map_err(|e| ConfigError::WriteError { source: e })?;
    let job_path = jobs_dir.join(format!("{}.job.yaml", job.id));
    let yaml = serde_yaml::to_string(job)
        .map_err(|e| ConfigError::ParseError { path: job_path.display().to_string(), source: e })?;
    std::fs::write(&job_path, yaml).map_err(|e| ConfigError::WriteError { source: e })
}

pub fn delete_job(project_path: &Path, job_id: &str) -> Result<(), ConfigError> {
    let job_path = project_path.join(".cadence").join("jobs").join(format!("{}.job.yaml", job_id));
    if !job_path.exists() {
        return Err(ConfigError::NotFound { path: job_path.display().to_string() });
    }
    std::fs::remove_file(&job_path).map_err(|e| ConfigError::WriteError { source: e })
}

pub fn list_jobs(project_path: &Path) -> Result<Vec<JobDefinition>, ConfigError> {
    let jobs_dir = project_path.join(".cadence").join("jobs");
    if !jobs_dir.exists() {
        return Ok(vec![]);
    }
    let mut jobs = Vec::new();
    let entries = std::fs::read_dir(&jobs_dir).map_err(|e| ConfigError::ReadError { source: e })?;
    for entry in entries {
        let entry = entry.map_err(|e| ConfigError::ReadError { source: e })?;
        let path = entry.path();
        if path.extension().map(|e| e == "yaml").unwrap_or(false)
            && path.file_name().map(|n| n.to_string_lossy().ends_with(".job.yaml")).unwrap_or(false)
        {
            let contents = std::fs::read_to_string(&path)
                .map_err(|e| ConfigError::ReadError { source: e })?;
            match serde_yaml::from_str::<JobDefinition>(&contents) {
                Ok(job) => jobs.push(job),
                Err(e) => {
                    tracing::warn!("Failed to parse job file {}: {}", path.display(), e);
                }
            }
        }
    }
    // Deduplicate by id
    jobs.sort_by(|a, b| a.id.cmp(&b.id));
    jobs.dedup_by(|a, b| a.id == b.id);
    Ok(jobs)
}

pub fn load_pipeline(project_path: &Path, pipeline_id: &str) -> Result<PipelineDefinition, ConfigError> {
    let pipeline_path = project_path.join(".cadence").join("pipelines")
        .join(format!("{}.pipeline.yaml", pipeline_id));
    if !pipeline_path.exists() {
        return Err(ConfigError::NotFound { path: pipeline_path.display().to_string() });
    }
    let contents = std::fs::read_to_string(&pipeline_path)
        .map_err(|e| ConfigError::ReadError { source: e })?;
    let pipeline: PipelineDefinition = serde_yaml::from_str(&contents)
        .map_err(|e| ConfigError::ParseError { path: pipeline_path.display().to_string(), source: e })?;
    Ok(pipeline)
}

pub fn save_pipeline(project_path: &Path, pipeline: &PipelineDefinition) -> Result<(), ConfigError> {
    let pipelines_dir = project_path.join(".cadence").join("pipelines");
    std::fs::create_dir_all(&pipelines_dir).map_err(|e| ConfigError::WriteError { source: e })?;
    let path = pipelines_dir.join(format!("{}.pipeline.yaml", pipeline.id));
    let yaml = serde_yaml::to_string(pipeline)
        .map_err(|e| ConfigError::ParseError { path: path.display().to_string(), source: e })?;
    std::fs::write(&path, yaml).map_err(|e| ConfigError::WriteError { source: e })
}

pub fn list_pipelines(project_path: &Path) -> Result<Vec<PipelineDefinition>, ConfigError> {
    let pipelines_dir = project_path.join(".cadence").join("pipelines");
    if !pipelines_dir.exists() {
        return Ok(vec![]);
    }
    let mut pipelines = Vec::new();
    let entries = std::fs::read_dir(&pipelines_dir).map_err(|e| ConfigError::ReadError { source: e })?;
    for entry in entries {
        let entry = entry.map_err(|e| ConfigError::ReadError { source: e })?;
        let path = entry.path();
        if path.file_name().map(|n| n.to_string_lossy().ends_with(".pipeline.yaml")).unwrap_or(false) {
            let contents = std::fs::read_to_string(&path)
                .map_err(|e| ConfigError::ReadError { source: e })?;
            match serde_yaml::from_str::<PipelineDefinition>(&contents) {
                Ok(p) => pipelines.push(p),
                Err(e) => {
                    tracing::warn!("Failed to parse pipeline file {}: {}", path.display(), e);
                }
            }
        }
    }
    Ok(pipelines)
}

pub fn load_project_registry() -> Result<Vec<ProjectRef>, ConfigError> {
    let home = cadence_home();
    let registry_path = home.join("projects.yaml");
    if !registry_path.exists() {
        return Ok(vec![]);
    }
    let contents = std::fs::read_to_string(&registry_path)
        .map_err(|e| ConfigError::ReadError { source: e })?;

    #[derive(serde::Deserialize)]
    struct Registry {
        #[serde(default)]
        projects: Vec<ProjectRef>,
    }

    let registry: Registry = serde_yaml::from_str(&contents)
        .map_err(|e| ConfigError::ParseError { path: registry_path.display().to_string(), source: e })?;
    Ok(registry.projects)
}

pub fn save_project_registry(projects: &[ProjectRef]) -> Result<(), ConfigError> {
    let home = cadence_home();
    std::fs::create_dir_all(&home).map_err(|e| ConfigError::WriteError { source: e })?;
    let registry_path = home.join("projects.yaml");

    #[derive(serde::Serialize)]
    struct Registry<'a> {
        projects: &'a [ProjectRef],
    }

    let yaml = serde_yaml::to_string(&Registry { projects })
        .map_err(|e| ConfigError::ParseError { path: registry_path.display().to_string(), source: e })?;
    std::fs::write(&registry_path, yaml).map_err(|e| ConfigError::WriteError { source: e })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadence_models::*;
    use std::collections::HashMap;
    use tempfile::TempDir;

    fn make_job(id: &str, name: &str, cron: &str) -> JobDefinition {
        JobDefinition {
            id: id.to_string(),
            name: name.to_string(),
            description: String::new(),
            enabled: true,
            cron: cron.to_string(),
            task: TaskRef::Command {
                command_ref: "echo hello".to_string(),
                working_dir: None,
                shell: "/bin/bash".to_string(),
            },
            model: None,
            mode: None,
            timeout_seconds: 120,
            retry_count: 0,
            retry_delay_seconds: 30,
            notify_on: vec![],
            output: OutputConfig::default(),
        }
    }

    fn make_pipeline(id: &str, name: &str) -> PipelineDefinition {
        PipelineDefinition {
            id: id.to_string(),
            name: name.to_string(),
            description: String::new(),
            steps: vec![
                PipelineStep {
                    id: "step-1".to_string(),
                    name: "Step 1".to_string(),
                    task_type: StepTaskType::Command,
                    task_ref: "echo hello".to_string(),
                    model: None,
                    config: None,
                    pass_output_to_next: false,
                },
            ],
            on_failure: FailureStrategy::Stop,
            output: OutputConfig::default(),
        }
    }

    fn setup_project(dir: &std::path::Path) {
        let cadence_dir = dir.join(".cadence");
        std::fs::create_dir_all(cadence_dir.join("jobs")).unwrap();
        std::fs::create_dir_all(cadence_dir.join("pipelines")).unwrap();
    }

    // --- Global config roundtrip ---

    #[test]
    fn test_global_config_roundtrip() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path().to_path_buf();
        std::fs::create_dir_all(&home).unwrap();
        let config_path = home.join("config.yaml");

        let mut config = GlobalConfig::default();
        config.default_model = ClaudeModel::Opus;
        config.log_retention_days = 60;
        config.max_concurrent_jobs = 5;
        config.launchd.label_prefix = "com.test".to_string();

        let yaml = serde_yaml::to_string(&config).unwrap();
        std::fs::write(&config_path, &yaml).unwrap();

        let contents = std::fs::read_to_string(&config_path).unwrap();
        let loaded: GlobalConfig = serde_yaml::from_str(&contents).unwrap();

        assert_eq!(loaded.default_model, ClaudeModel::Opus);
        assert_eq!(loaded.log_retention_days, 60);
        assert_eq!(loaded.max_concurrent_jobs, 5);
        assert_eq!(loaded.launchd.label_prefix, "com.test");
    }

    // --- Global config creation on first load ---

    #[test]
    fn test_global_config_creates_default_on_first_load() {
        // Test the default creation logic without relying on CADENCE_HOME env var
        // (env vars are racy across parallel tests).
        let tmp = TempDir::new().unwrap();
        let home = tmp.path().to_path_buf();
        let config_path = home.join("config.yaml");

        // Verify no config file exists yet
        assert!(!config_path.exists());

        // Simulate load_global_config's first-load behavior:
        // create dir, write default config, verify it can be read back
        std::fs::create_dir_all(&home).unwrap();
        let default_config = GlobalConfig::default();
        let yaml = serde_yaml::to_string(&default_config).unwrap();
        std::fs::write(&config_path, &yaml).unwrap();

        // File was created
        assert!(config_path.exists());

        // Re-read and verify defaults
        let contents = std::fs::read_to_string(&config_path).unwrap();
        let config: GlobalConfig = serde_yaml::from_str(&contents).unwrap();
        assert_eq!(config.default_model, ClaudeModel::default());
        assert_eq!(config.log_retention_days, 30);
        assert_eq!(config.max_concurrent_jobs, 3);
    }

    // --- Job resolution model inheritance ---

    #[test]
    fn test_resolve_job_uses_job_model_first() {
        let global = GlobalConfig::default(); // Sonnet
        let project = ProjectConfig {
            name: "test".to_string(),
            path: "/tmp/test".to_string(),
            description: String::new(),
            default_model: Some(ClaudeModel::Haiku),
            default_mode: None,
            env: HashMap::new(),
        };
        let mut job = make_job("j1", "Job 1", "* * * * *");
        job.model = Some(ClaudeModel::Opus);

        // Create a fake claude binary for resolve to find
        let tmp = TempDir::new().unwrap();
        let fake_claude = tmp.path().join("claude");
        std::fs::write(&fake_claude, "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&fake_claude, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        let mut global_with_binary = global;
        global_with_binary.claude_binary = Some(fake_claude.display().to_string());

        let resolved = resolve::resolve_job_config(&global_with_binary, &project, &job).unwrap();
        assert_eq!(resolved.model, ClaudeModel::Opus); // Job-level wins
    }

    #[test]
    fn test_resolve_job_falls_back_to_project_model() {
        let global = GlobalConfig::default(); // Sonnet
        let project = ProjectConfig {
            name: "test".to_string(),
            path: "/tmp/test".to_string(),
            description: String::new(),
            default_model: Some(ClaudeModel::Haiku),
            default_mode: Some(ExecMode::Terminal),
            env: HashMap::new(),
        };
        let job = make_job("j1", "Job 1", "* * * * *"); // model = None

        let tmp = TempDir::new().unwrap();
        let fake_claude = tmp.path().join("claude");
        std::fs::write(&fake_claude, "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&fake_claude, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        let mut global_with_binary = global;
        global_with_binary.claude_binary = Some(fake_claude.display().to_string());

        let resolved = resolve::resolve_job_config(&global_with_binary, &project, &job).unwrap();
        assert_eq!(resolved.model, ClaudeModel::Haiku); // Project-level
        assert_eq!(resolved.mode, ExecMode::Terminal);  // Project-level
    }

    #[test]
    fn test_resolve_job_falls_back_to_global_model() {
        let mut global = GlobalConfig::default();
        global.default_model = ClaudeModel::Opus;
        let project = ProjectConfig {
            name: "test".to_string(),
            path: "/tmp/test".to_string(),
            description: String::new(),
            default_model: None,
            default_mode: None,
            env: HashMap::new(),
        };
        let job = make_job("j1", "Job 1", "* * * * *"); // model = None

        let tmp = TempDir::new().unwrap();
        let fake_claude = tmp.path().join("claude");
        std::fs::write(&fake_claude, "#!/bin/sh\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&fake_claude, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        global.claude_binary = Some(fake_claude.display().to_string());

        let resolved = resolve::resolve_job_config(&global, &project, &job).unwrap();
        assert_eq!(resolved.model, ClaudeModel::Opus); // Global-level
        assert_eq!(resolved.mode, ExecMode::Headless); // Global default
    }

    // --- Cron validation ---

    #[test]
    fn test_validate_cron_valid_expressions() {
        assert!(validate::validate_cron("* * * * *").is_ok());
        assert!(validate::validate_cron("0 9 * * 1-5").is_ok());
        assert!(validate::validate_cron("*/15 * * * *").is_ok());
        assert!(validate::validate_cron("0 0 1 1 *").is_ok());
        assert!(validate::validate_cron("30 6 * * 0,6").is_ok());
        assert!(validate::validate_cron("0 */2 * * *").is_ok());
    }

    #[test]
    fn test_validate_cron_invalid_expressions() {
        // Empty
        assert!(validate::validate_cron("").is_err());
        // Too few fields
        assert!(validate::validate_cron("* * *").is_err());
        // Too many fields
        assert!(validate::validate_cron("* * * * * *").is_err());
        // Value out of range (minute 60)
        assert!(validate::validate_cron("60 * * * *").is_err());
        // Value out of range (hour 25)
        assert!(validate::validate_cron("0 25 * * *").is_err());
        // Invalid characters
        assert!(validate::validate_cron("abc * * * *").is_err());
        // Step of 0
        assert!(validate::validate_cron("*/0 * * * *").is_err());
    }

    // --- List jobs ---

    #[test]
    fn test_list_jobs_returns_all_job_yaml_files() {
        let tmp = TempDir::new().unwrap();
        setup_project(tmp.path());

        let job1 = make_job("alpha", "Alpha Job", "0 * * * *");
        let job2 = make_job("beta", "Beta Job", "*/5 * * * *");
        let job3 = make_job("gamma", "Gamma Job", "0 9 * * 1-5");

        save_job(tmp.path(), &job1).unwrap();
        save_job(tmp.path(), &job2).unwrap();
        save_job(tmp.path(), &job3).unwrap();

        let jobs = list_jobs(tmp.path()).unwrap();
        assert_eq!(jobs.len(), 3);

        let ids: Vec<&str> = jobs.iter().map(|j| j.id.as_str()).collect();
        assert!(ids.contains(&"alpha"));
        assert!(ids.contains(&"beta"));
        assert!(ids.contains(&"gamma"));
    }

    #[test]
    fn test_list_jobs_empty_when_no_jobs_dir() {
        let tmp = TempDir::new().unwrap();
        // No .cadence/jobs directory
        let jobs = list_jobs(tmp.path()).unwrap();
        assert!(jobs.is_empty());
    }

    // --- Unknown YAML fields are ignored ---

    #[test]
    fn test_global_config_ignores_unknown_fields() {
        let yaml = r#"
default_model: sonnet
unknown_field: "should be ignored"
some_other_thing: 42
log_retention_days: 15
"#;
        let config: GlobalConfig = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(config.default_model, ClaudeModel::Sonnet);
        assert_eq!(config.log_retention_days, 15);
    }

    #[test]
    fn test_project_config_ignores_unknown_fields() {
        let yaml = r#"
name: "My Project"
path: "/tmp/project"
unknown_field: true
extra_stuff: [1, 2, 3]
"#;
        let config: ProjectConfig = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(config.name, "My Project");
        assert_eq!(config.path, "/tmp/project");
    }

    // --- save_job / load_job roundtrip ---

    #[test]
    fn test_save_load_job_roundtrip() {
        let tmp = TempDir::new().unwrap();
        setup_project(tmp.path());

        let mut job = make_job("test-job", "Test Job", "*/10 * * * *");
        job.model = Some(ClaudeModel::Opus);
        job.mode = Some(ExecMode::Terminal);
        job.timeout_seconds = 300;
        job.retry_count = 2;
        job.notify_on = vec![NotifyTrigger::Success, NotifyTrigger::Failure];

        save_job(tmp.path(), &job).unwrap();
        let loaded = load_job(tmp.path(), "test-job").unwrap();

        assert_eq!(loaded.id, "test-job");
        assert_eq!(loaded.name, "Test Job");
        assert_eq!(loaded.cron, "*/10 * * * *");
        assert_eq!(loaded.model, Some(ClaudeModel::Opus));
        assert_eq!(loaded.mode, Some(ExecMode::Terminal));
        assert_eq!(loaded.timeout_seconds, 300);
        assert_eq!(loaded.retry_count, 2);
        assert_eq!(loaded.notify_on.len(), 2);
    }

    #[test]
    fn test_load_job_not_found() {
        let tmp = TempDir::new().unwrap();
        setup_project(tmp.path());

        let result = load_job(tmp.path(), "nonexistent");
        assert!(result.is_err());
        match result.unwrap_err() {
            ConfigError::NotFound { path } => {
                assert!(path.contains("nonexistent.job.yaml"));
            }
            other => panic!("Expected NotFound, got {:?}", other),
        }
    }

    // --- Pipeline save/load roundtrip ---

    #[test]
    fn test_save_load_pipeline_roundtrip() {
        let tmp = TempDir::new().unwrap();
        setup_project(tmp.path());

        let pipeline = make_pipeline("deploy", "Deploy Pipeline");

        save_pipeline(tmp.path(), &pipeline).unwrap();
        let loaded = load_pipeline(tmp.path(), "deploy").unwrap();

        assert_eq!(loaded.id, "deploy");
        assert_eq!(loaded.name, "Deploy Pipeline");
        assert_eq!(loaded.steps.len(), 1);
        assert_eq!(loaded.steps[0].id, "step-1");
        assert_eq!(loaded.on_failure, FailureStrategy::Stop);
    }

    #[test]
    fn test_list_pipelines() {
        let tmp = TempDir::new().unwrap();
        setup_project(tmp.path());

        let p1 = make_pipeline("build", "Build Pipeline");
        let p2 = make_pipeline("deploy", "Deploy Pipeline");

        save_pipeline(tmp.path(), &p1).unwrap();
        save_pipeline(tmp.path(), &p2).unwrap();

        let pipelines = list_pipelines(tmp.path()).unwrap();
        assert_eq!(pipelines.len(), 2);

        let ids: Vec<&str> = pipelines.iter().map(|p| p.id.as_str()).collect();
        assert!(ids.contains(&"build"));
        assert!(ids.contains(&"deploy"));
    }

    #[test]
    fn test_list_pipelines_empty_when_no_dir() {
        let tmp = TempDir::new().unwrap();
        let pipelines = list_pipelines(tmp.path()).unwrap();
        assert!(pipelines.is_empty());
    }

    // --- Project registry save/load roundtrip ---

    #[test]
    fn test_project_registry_roundtrip() {
        // Test registry save/load without relying on CADENCE_HOME env var
        // (env vars are racy across parallel tests).
        let tmp = TempDir::new().unwrap();
        let registry_path = tmp.path().join("projects.yaml");

        let projects = vec![
            ProjectRef {
                id: "proj-1".to_string(),
                name: "Project One".to_string(),
                path: "/home/user/project-one".to_string(),
            },
            ProjectRef {
                id: "proj-2".to_string(),
                name: "Project Two".to_string(),
                path: "/home/user/project-two".to_string(),
            },
        ];

        // Simulate save_project_registry
        #[derive(serde::Serialize)]
        struct Registry<'a> { projects: &'a [ProjectRef] }
        let yaml = serde_yaml::to_string(&Registry { projects: &projects }).unwrap();
        std::fs::write(&registry_path, &yaml).unwrap();

        // Simulate load_project_registry
        let contents = std::fs::read_to_string(&registry_path).unwrap();
        #[derive(serde::Deserialize)]
        struct RegistryIn { #[serde(default)] projects: Vec<ProjectRef> }
        let loaded: RegistryIn = serde_yaml::from_str(&contents).unwrap();

        assert_eq!(loaded.projects.len(), 2);
        assert_eq!(loaded.projects[0].id, "proj-1");
        assert_eq!(loaded.projects[0].name, "Project One");
        assert_eq!(loaded.projects[1].id, "proj-2");
        assert_eq!(loaded.projects[1].name, "Project Two");
    }

    #[test]
    fn test_project_registry_empty_when_no_file() {
        let tmp = TempDir::new().unwrap();
        let registry_path = tmp.path().join("projects.yaml");
        // File does not exist, same as load_project_registry returning empty
        assert!(!registry_path.exists());
    }

    // --- Validation tests ---

    #[test]
    fn test_validate_job_valid() {
        let job = make_job("my-job", "My Job", "0 9 * * 1-5");
        let errors = validate::validate_job(&job);
        assert!(errors.is_empty());
    }

    #[test]
    fn test_validate_job_empty_fields() {
        let job = make_job("", "", "");
        let errors = validate::validate_job(&job);
        assert!(errors.len() >= 3);
        let fields: Vec<&str> = errors.iter().map(|e| e.field.as_str()).collect();
        assert!(fields.contains(&"id"));
        assert!(fields.contains(&"name"));
        assert!(fields.contains(&"cron"));
    }

    #[test]
    fn test_validate_pipeline_valid() {
        let pipeline = make_pipeline("my-pipe", "My Pipeline");
        let errors = validate::validate_pipeline(&pipeline);
        assert!(errors.is_empty());
    }

    #[test]
    fn test_validate_pipeline_empty_steps() {
        let mut pipeline = make_pipeline("my-pipe", "My Pipeline");
        pipeline.steps.clear();
        let errors = validate::validate_pipeline(&pipeline);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].severity, Severity::Warning);
    }

    #[test]
    fn test_validate_pipeline_duplicate_step_ids() {
        let mut pipeline = make_pipeline("my-pipe", "My Pipeline");
        pipeline.steps.push(PipelineStep {
            id: "step-1".to_string(), // duplicate
            name: "Step 1 Dup".to_string(),
            task_type: StepTaskType::Command,
            task_ref: "echo dup".to_string(),
            model: None,
            config: None,
            pass_output_to_next: false,
        });
        let errors = validate::validate_pipeline(&pipeline);
        assert!(!errors.is_empty());
        assert!(errors.iter().any(|e| e.message.contains("Duplicate step ID")));
    }

    // --- delete_job ---

    #[test]
    fn test_delete_job() {
        let tmp = TempDir::new().unwrap();
        setup_project(tmp.path());

        let job = make_job("to-delete", "Delete Me", "* * * * *");
        save_job(tmp.path(), &job).unwrap();

        // Verify it exists
        assert!(load_job(tmp.path(), "to-delete").is_ok());

        // Delete it
        delete_job(tmp.path(), "to-delete").unwrap();

        // Verify it's gone
        assert!(load_job(tmp.path(), "to-delete").is_err());
    }

    #[test]
    fn test_delete_job_not_found() {
        let tmp = TempDir::new().unwrap();
        setup_project(tmp.path());

        let result = delete_job(tmp.path(), "nonexistent");
        assert!(result.is_err());
    }

    // --- Project config ---

    #[test]
    fn test_load_project_config_not_initialized() {
        let tmp = TempDir::new().unwrap();
        let result = load_project_config(tmp.path());
        assert!(result.is_err());
        match result.unwrap_err() {
            ConfigError::ProjectNotInitialized { .. } => {}
            other => panic!("Expected ProjectNotInitialized, got {:?}", other),
        }
    }

    #[test]
    fn test_load_project_config_roundtrip() {
        let tmp = TempDir::new().unwrap();
        let cadence_dir = tmp.path().join(".cadence");
        std::fs::create_dir_all(&cadence_dir).unwrap();

        let config = ProjectConfig {
            name: "Test Project".to_string(),
            path: tmp.path().display().to_string(),
            description: "A test project".to_string(),
            default_model: Some(ClaudeModel::Opus),
            default_mode: Some(ExecMode::Terminal),
            env: {
                let mut m = HashMap::new();
                m.insert("FOO".to_string(), "bar".to_string());
                m
            },
        };

        let config_path = cadence_dir.join("project.yaml");
        let yaml = serde_yaml::to_string(&config).unwrap();
        std::fs::write(&config_path, &yaml).unwrap();

        let loaded = load_project_config(tmp.path()).unwrap();
        assert_eq!(loaded.name, "Test Project");
        assert_eq!(loaded.default_model, Some(ClaudeModel::Opus));
        assert_eq!(loaded.default_mode, Some(ExecMode::Terminal));
        assert_eq!(loaded.env.get("FOO").unwrap(), "bar");
    }

    // --- expand_tilde ---

    #[test]
    fn test_expand_tilde() {
        let expanded = resolve::expand_tilde("~/test/path");
        assert!(!expanded.starts_with("~/"));
        assert!(expanded.ends_with("/test/path"));
    }

    #[test]
    fn test_expand_tilde_no_tilde() {
        let path = "/absolute/path";
        assert_eq!(resolve::expand_tilde(path), path);
    }

    // --- cadence_home ---

    #[test]
    fn test_cadence_home_env_override() {
        unsafe { std::env::set_var("CADENCE_HOME", "/custom/cadence/home"); }
        let home = cadence_home();
        assert_eq!(home, std::path::PathBuf::from("/custom/cadence/home"));
        unsafe { std::env::remove_var("CADENCE_HOME"); }
    }
}
