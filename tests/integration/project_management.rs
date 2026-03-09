/// Integration test: Project management
///
/// Tests project init, discovery, library enumeration, and registry.
use std::path::PathBuf;

use cadence_models::*;

#[test]
fn test_init_project_creates_directory_structure() {
    let tmp = tempfile::TempDir::new().unwrap();
    let project_path = tmp.path().to_path_buf();

    cadence_project::init::init_project(&project_path, "my-project").unwrap();

    // Verify directory structure
    assert!(project_path.join(".cadence").exists());
    assert!(project_path.join(".cadence/project.yaml").exists());
    assert!(project_path.join(".cadence/jobs").exists());
    assert!(project_path.join(".cadence/pipelines").exists());
    assert!(project_path.join(".cadence/skills").exists());
    assert!(project_path.join(".cadence/prompts").exists());
    assert!(project_path.join(".cadence/commands").exists());
    assert!(project_path.join(".cadence/logs").exists());
    assert!(project_path.join(".cadence/results").exists());

    // Verify project.yaml content
    let config = cadence_config::load_project_config(&project_path).unwrap();
    assert_eq!(config.name, "my-project");
}

#[test]
fn test_init_project_is_idempotent() {
    let tmp = tempfile::TempDir::new().unwrap();
    let project_path = tmp.path().to_path_buf();

    // Init twice
    cadence_project::init::init_project(&project_path, "my-project").unwrap();
    cadence_project::init::init_project(&project_path, "my-project").unwrap();

    // Should still work fine
    assert!(project_path.join(".cadence/project.yaml").exists());
    let config = cadence_config::load_project_config(&project_path).unwrap();
    assert_eq!(config.name, "my-project");
}

#[test]
fn test_discover_project() {
    let tmp = tempfile::TempDir::new().unwrap();
    let project_path = tmp.path().to_path_buf();

    // Not a project yet
    assert!(!cadence_project::discover::is_cadence_project(&project_path));

    // Init it
    cadence_project::init::init_project(&project_path, "discovered").unwrap();

    // Now it's a project
    assert!(cadence_project::discover::is_cadence_project(&project_path));
}

#[test]
fn test_project_with_jobs_and_pipelines() {
    let tmp = tempfile::TempDir::new().unwrap();
    let project_path = tmp.path().to_path_buf();
    cadence_project::init::init_project(&project_path, "full-project").unwrap();

    // Create some jobs
    let job = JobDefinition {
        id: "test-job".to_string(),
        name: "Test Job".to_string(),
        description: "A test job".to_string(),
        enabled: true,
        cron: "0 9 * * 1-5".to_string(),
        task: TaskRef::Command {
            command_ref: "echo test".to_string(),
            working_dir: None,
            shell: "/bin/bash".to_string(),
        },
        model: Some(ClaudeModel::Sonnet),
        mode: Some(ExecMode::Headless),
        timeout_seconds: 120,
        retry_count: 1,
        retry_delay_seconds: 30,
        notify_on: vec![NotifyTrigger::Failure],
        output: OutputConfig::default(),
    };
    cadence_config::save_job(&project_path, &job).unwrap();

    // Create a pipeline
    let pipeline = PipelineDefinition {
        id: "test-pipeline".to_string(),
        name: "Test Pipeline".to_string(),
        description: "A test pipeline".to_string(),
        steps: vec![
            PipelineStep {
                id: "s1".to_string(),
                name: "Step 1".to_string(),
                task_type: StepTaskType::Command,
                task_ref: "echo step1".to_string(),
                model: None,
                config: None,
                pass_output_to_next: true,
            },
            PipelineStep {
                id: "s2".to_string(),
                name: "Step 2".to_string(),
                task_type: StepTaskType::Prompt,
                task_ref: "Summarize: {s1.output}".to_string(),
                model: Some(ClaudeModel::Opus),
                config: None,
                pass_output_to_next: false,
            },
        ],
        on_failure: FailureStrategy::Stop,
        output: OutputConfig::default(),
    };
    cadence_config::save_pipeline(&project_path, &pipeline).unwrap();

    // Verify both are accessible
    let jobs = cadence_config::list_jobs(&project_path).unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].id, "test-job");

    let pipelines = cadence_config::list_pipelines(&project_path).unwrap();
    assert_eq!(pipelines.len(), 1);
    assert_eq!(pipelines[0].id, "test-pipeline");
    assert_eq!(pipelines[0].steps.len(), 2);
}

#[test]
fn test_project_skill_listing() {
    let tmp = tempfile::TempDir::new().unwrap();
    let project_path = tmp.path().to_path_buf();
    cadence_project::init::init_project(&project_path, "skill-project").unwrap();

    // Create a skill directory
    let skill_dir = project_path.join(".cadence/skills/test-skill");
    std::fs::create_dir_all(&skill_dir).unwrap();
    std::fs::write(skill_dir.join("PROMPT.md"), "# Test Skill\nDo something useful.").unwrap();

    // List skills
    let skills = cadence_project::library::list_skills(&project_path).unwrap();
    assert!(skills.iter().any(|s| s.id == "test-skill"));
}

#[test]
fn test_project_prompt_listing() {
    let tmp = tempfile::TempDir::new().unwrap();
    let project_path = tmp.path().to_path_buf();
    cadence_project::init::init_project(&project_path, "prompt-project").unwrap();

    // Create a prompt file
    let prompts_dir = project_path.join(".cadence/prompts");
    std::fs::write(prompts_dir.join("summarize.md"), "Summarize the following:").unwrap();

    // List prompts
    let prompts = cadence_project::library::list_prompts(&project_path).unwrap();
    assert!(prompts.iter().any(|p| p.id == "summarize"));
}

#[test]
fn test_project_config_with_env_vars() {
    let tmp = tempfile::TempDir::new().unwrap();
    let project_path = tmp.path().to_path_buf();
    cadence_project::init::init_project(&project_path, "env-project").unwrap();

    // Update project config with env vars
    let config_path = project_path.join(".cadence/project.yaml");
    let yaml = r#"
name: env-project
path: /tmp/env-project
description: Project with env vars
env:
  RUST_LOG: debug
  PROJECT_ROOT: /tmp/env-project
  CUSTOM_VAR: hello
"#;
    std::fs::write(&config_path, yaml).unwrap();

    let config = cadence_config::load_project_config(&project_path).unwrap();
    assert_eq!(config.name, "env-project");
    assert_eq!(config.env.get("RUST_LOG").unwrap(), "debug");
    assert_eq!(config.env.get("CUSTOM_VAR").unwrap(), "hello");
    assert_eq!(config.env.len(), 3);
}

#[test]
fn test_cron_integration_with_job() {
    // Parse a cron expression from a job and calculate next run
    let cron_expr = "0 9 * * 1-5";
    let schedule = cadence_cron::parse(cron_expr).unwrap();

    // Calculate next run
    let now = chrono::Utc::now();
    let next = cadence_cron::next_run(&schedule, &now);
    assert!(next.is_some());

    // Verify it's in the future
    let next = next.unwrap();
    assert!(next > now);

    // Human description
    let desc = cadence_cron::human::describe(&schedule);
    assert!(!desc.is_empty());
}
