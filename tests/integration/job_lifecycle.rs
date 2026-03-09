/// Integration test: Full job lifecycle
///
/// 1. Init project in temp dir
/// 2. Create a command job (echo "hello")
/// 3. Generate plist (verify content)
/// 4. Verify log structures
/// 5. Delete job
/// 6. Verify cleanup
use std::collections::HashMap;
use std::path::PathBuf;

use cadence_config::{GlobalConfig, ProjectConfig};
use cadence_models::*;

fn make_echo_job() -> JobDefinition {
    JobDefinition {
        id: "echo-test".to_string(),
        name: "Echo Test".to_string(),
        description: "Simple echo command for testing".to_string(),
        enabled: true,
        cron: "*/15 * * * *".to_string(),
        task: TaskRef::Command {
            command_ref: "echo hello world".to_string(),
            working_dir: None,
            shell: "/bin/bash".to_string(),
        },
        model: None,
        mode: None,
        timeout_seconds: 30,
        retry_count: 0,
        retry_delay_seconds: 10,
        notify_on: vec![],
        output: OutputConfig::default(),
    }
}

#[test]
fn test_full_job_lifecycle() {
    let tmp = tempfile::TempDir::new().unwrap();
    let project_path = tmp.path().to_path_buf();

    // 1. Init project
    cadence_project::init::init_project(&project_path, "test-project").unwrap();
    assert!(project_path.join(".cadence").exists());
    assert!(project_path.join(".cadence").join("project.yaml").exists());
    assert!(project_path.join(".cadence").join("jobs").exists());
    assert!(project_path.join(".cadence").join("pipelines").exists());
    assert!(project_path.join(".cadence").join("skills").exists());
    assert!(project_path.join(".cadence").join("prompts").exists());
    assert!(project_path.join(".cadence").join("commands").exists());

    // 2. Create a command job
    let job = make_echo_job();
    cadence_config::save_job(&project_path, &job).unwrap();

    // Verify it was saved
    let loaded = cadence_config::load_job(&project_path, "echo-test").unwrap();
    assert_eq!(loaded.id, "echo-test");
    assert_eq!(loaded.name, "Echo Test");
    assert!(loaded.enabled);
    assert_eq!(loaded.cron, "*/15 * * * *");

    // 3. Generate plist (verify content)
    let global_config = GlobalConfig::default();
    let runner_binary = PathBuf::from("/usr/local/bin/cadence-runner");
    let env = HashMap::new();

    let plist_content = cadence_launchd::generate_plist(
        &job,
        &project_path,
        "test-project",
        &runner_binary,
        &global_config.launchd,
        &env,
    )
    .unwrap();

    assert!(plist_content.contains("com.cadence.test-project.echo-test"));
    assert!(plist_content.contains("cadence-runner"));
    assert!(plist_content.contains("--project"));
    assert!(plist_content.contains("--job"));
    assert!(plist_content.contains("echo-test"));
    assert!(plist_content.contains("<key>StartCalendarInterval</key>"));
    assert!(plist_content.contains("<key>RunAtLoad</key>"));
    assert!(plist_content.contains("<false/>"));

    // 4. Verify list_jobs sees it
    let jobs = cadence_config::list_jobs(&project_path).unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].id, "echo-test");

    // 5. Write some log data
    let log_dir = project_path.join(".cadence").join("logs");
    cadence_logger::file::write_stdout(&log_dir, "echo-test", "hello world\n").unwrap();

    let result = JobResult {
        job_id: "echo-test".to_string(),
        project_id: "test-project".to_string(),
        status: JobStatus::Success,
        started_at: chrono::Utc::now(),
        finished_at: Some(chrono::Utc::now()),
        duration_ms: Some(50),
        exit_code: Some(0),
        stdout_path: None,
        stderr_path: None,
        result_path: None,
        error_message: None,
        attempt: 1,
    };
    cadence_logger::file::write_result(&log_dir, "echo-test", &result).unwrap();

    // 6. Query log history
    let history = cadence_logger::query::job_history(&log_dir, "echo-test", 10).unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].job_id, "echo-test");
    assert_eq!(history[0].status, JobStatus::Success);

    // 7. Tail logs
    let lines = cadence_logger::query::tail_log(&log_dir, "echo-test", 10).unwrap();
    assert!(!lines.is_empty());
    assert!(lines[0].contains("hello world"));

    // 8. Delete job
    cadence_config::delete_job(&project_path, "echo-test").unwrap();
    let jobs = cadence_config::list_jobs(&project_path).unwrap();
    assert!(jobs.is_empty());

    // Verify job file no longer exists
    let job_path = project_path.join(".cadence/jobs/echo-test.job.yaml");
    assert!(!job_path.exists());
}

#[test]
fn test_job_enable_disable_cycle() {
    let tmp = tempfile::TempDir::new().unwrap();
    let project_path = tmp.path().to_path_buf();
    cadence_project::init::init_project(&project_path, "test-project").unwrap();

    let mut job = make_echo_job();
    job.enabled = true;
    cadence_config::save_job(&project_path, &job).unwrap();

    // Verify enabled
    let loaded = cadence_config::load_job(&project_path, "echo-test").unwrap();
    assert!(loaded.enabled);

    // Disable
    job.enabled = false;
    cadence_config::save_job(&project_path, &job).unwrap();

    let loaded = cadence_config::load_job(&project_path, "echo-test").unwrap();
    assert!(!loaded.enabled);

    // Re-enable
    job.enabled = true;
    cadence_config::save_job(&project_path, &job).unwrap();

    let loaded = cadence_config::load_job(&project_path, "echo-test").unwrap();
    assert!(loaded.enabled);
}

#[test]
fn test_multiple_jobs_in_project() {
    let tmp = tempfile::TempDir::new().unwrap();
    let project_path = tmp.path().to_path_buf();
    cadence_project::init::init_project(&project_path, "multi-job").unwrap();

    // Create 3 different jobs
    for (id, name, cron) in [
        ("job-alpha", "Alpha", "0 * * * *"),
        ("job-beta", "Beta", "*/5 * * * *"),
        ("job-gamma", "Gamma", "0 9 * * 1-5"),
    ] {
        let mut job = make_echo_job();
        job.id = id.to_string();
        job.name = name.to_string();
        job.cron = cron.to_string();
        cadence_config::save_job(&project_path, &job).unwrap();
    }

    let jobs = cadence_config::list_jobs(&project_path).unwrap();
    assert_eq!(jobs.len(), 3);

    let ids: Vec<&str> = jobs.iter().map(|j| j.id.as_str()).collect();
    assert!(ids.contains(&"job-alpha"));
    assert!(ids.contains(&"job-beta"));
    assert!(ids.contains(&"job-gamma"));

    // Delete one
    cadence_config::delete_job(&project_path, "job-beta").unwrap();
    let jobs = cadence_config::list_jobs(&project_path).unwrap();
    assert_eq!(jobs.len(), 2);

    let ids: Vec<&str> = jobs.iter().map(|j| j.id.as_str()).collect();
    assert!(!ids.contains(&"job-beta"));
}
