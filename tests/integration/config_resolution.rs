/// Integration test: Config resolution hierarchy
///
/// Tests the three-level config resolution: job → project → global
use std::collections::HashMap;
use cadence_config::{GlobalConfig, ProjectConfig};
use cadence_models::*;

fn make_job(id: &str) -> JobDefinition {
    JobDefinition {
        id: id.to_string(),
        name: format!("Job {}", id),
        description: String::new(),
        enabled: true,
        cron: "0 9 * * 1-5".to_string(),
        task: TaskRef::Command {
            command_ref: "echo test".to_string(),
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

fn make_global_with_fake_claude(model: ClaudeModel) -> (GlobalConfig, tempfile::TempDir) {
    let tmp = tempfile::TempDir::new().unwrap();
    let fake_claude = tmp.path().join("claude");
    std::fs::write(&fake_claude, "#!/bin/sh\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&fake_claude, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    let mut global = GlobalConfig::default();
    global.default_model = model;
    global.claude_binary = Some(fake_claude.display().to_string());
    (global, tmp)
}

#[test]
fn test_job_model_wins_over_project_and_global() {
    let (global, _tmp) = make_global_with_fake_claude(ClaudeModel::Haiku);

    let project = ProjectConfig {
        name: "test".to_string(),
        path: "/tmp/test".to_string(),
        description: String::new(),
        default_model: Some(ClaudeModel::Sonnet),
        default_mode: None,
        env: HashMap::new(),
    };

    let mut job = make_job("j1");
    job.model = Some(ClaudeModel::Opus);

    let resolved = cadence_config::resolve::resolve_job_config(&global, &project, &job).unwrap();
    assert_eq!(resolved.model, ClaudeModel::Opus);
}

#[test]
fn test_project_model_used_when_job_has_none() {
    let (global, _tmp) = make_global_with_fake_claude(ClaudeModel::Haiku);

    let project = ProjectConfig {
        name: "test".to_string(),
        path: "/tmp/test".to_string(),
        description: String::new(),
        default_model: Some(ClaudeModel::Sonnet),
        default_mode: Some(ExecMode::Terminal),
        env: HashMap::new(),
    };

    let job = make_job("j1"); // model = None

    let resolved = cadence_config::resolve::resolve_job_config(&global, &project, &job).unwrap();
    assert_eq!(resolved.model, ClaudeModel::Sonnet);
    assert_eq!(resolved.mode, ExecMode::Terminal);
}

#[test]
fn test_global_model_used_when_job_and_project_have_none() {
    let (mut global, _tmp) = make_global_with_fake_claude(ClaudeModel::Opus);

    let project = ProjectConfig {
        name: "test".to_string(),
        path: "/tmp/test".to_string(),
        description: String::new(),
        default_model: None,
        default_mode: None,
        env: HashMap::new(),
    };

    let job = make_job("j1"); // model = None

    let resolved = cadence_config::resolve::resolve_job_config(&global, &project, &job).unwrap();
    assert_eq!(resolved.model, ClaudeModel::Opus);
    assert_eq!(resolved.mode, ExecMode::Headless); // global default
}

#[test]
fn test_full_resolution_cascade() {
    // Start with all overrides, remove them one by one
    let (global, _tmp) = make_global_with_fake_claude(ClaudeModel::Haiku);

    let project = ProjectConfig {
        name: "cascade-test".to_string(),
        path: "/tmp/cascade".to_string(),
        description: String::new(),
        default_model: Some(ClaudeModel::Sonnet),
        default_mode: Some(ExecMode::Terminal),
        env: HashMap::new(),
    };

    // Step 1: Job has opus → expect opus
    let mut job = make_job("cascade");
    job.model = Some(ClaudeModel::Opus);
    job.mode = Some(ExecMode::Headless);

    let resolved = cadence_config::resolve::resolve_job_config(&global, &project, &job).unwrap();
    assert_eq!(resolved.model, ClaudeModel::Opus);
    assert_eq!(resolved.mode, ExecMode::Headless);

    // Step 2: Remove job model → expect sonnet (from project)
    job.model = None;
    job.mode = None;

    let resolved = cadence_config::resolve::resolve_job_config(&global, &project, &job).unwrap();
    assert_eq!(resolved.model, ClaudeModel::Sonnet);
    assert_eq!(resolved.mode, ExecMode::Terminal);

    // Step 3: Remove project model → expect haiku (from global)
    let project_no_model = ProjectConfig {
        name: "cascade-test".to_string(),
        path: "/tmp/cascade".to_string(),
        description: String::new(),
        default_model: None,
        default_mode: None,
        env: HashMap::new(),
    };

    let resolved =
        cadence_config::resolve::resolve_job_config(&global, &project_no_model, &job).unwrap();
    assert_eq!(resolved.model, ClaudeModel::Haiku);
    assert_eq!(resolved.mode, ExecMode::Headless); // global default
}

#[test]
fn test_mode_resolution_follows_same_hierarchy() {
    let (global, _tmp) = make_global_with_fake_claude(ClaudeModel::Sonnet);

    // Global default mode is Headless
    assert_eq!(global.default_mode, ExecMode::Headless);

    // Project overrides to Terminal
    let project = ProjectConfig {
        name: "mode-test".to_string(),
        path: "/tmp/mode-test".to_string(),
        description: String::new(),
        default_model: None,
        default_mode: Some(ExecMode::Terminal),
        env: HashMap::new(),
    };

    let job = make_job("mode-job");
    let resolved = cadence_config::resolve::resolve_job_config(&global, &project, &job).unwrap();
    assert_eq!(resolved.mode, ExecMode::Terminal); // project level

    // Job overrides back to Headless
    let mut job_with_mode = make_job("mode-job-2");
    job_with_mode.mode = Some(ExecMode::Headless);
    let resolved =
        cadence_config::resolve::resolve_job_config(&global, &project, &job_with_mode).unwrap();
    assert_eq!(resolved.mode, ExecMode::Headless); // job level wins
}
