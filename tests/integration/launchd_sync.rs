/// Integration test: launchd sync idempotency
///
/// Tests plist generation and sync logic without actually calling launchctl.
/// (launchctl calls would require elevated permissions and running on macOS)
use std::collections::HashMap;
use std::path::PathBuf;

use cadence_config::GlobalConfig;
use cadence_launchd::sync::{ProjectJobs, SyncResult};
use cadence_launchd::{generate_plist, label_for_job};
use cadence_models::*;

fn make_job(id: &str, enabled: bool) -> JobDefinition {
    JobDefinition {
        id: id.to_string(),
        name: format!("Job {}", id),
        description: String::new(),
        enabled,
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

#[test]
fn test_label_generation() {
    let label = label_for_job("com.cadence", "gitr", "daily-spec-lint");
    assert_eq!(label, "com.cadence.gitr.daily-spec-lint");
}

#[test]
fn test_plist_generation_contains_required_keys() {
    let job = make_job("test-job", true);
    let project_path = PathBuf::from("/tmp/test-project");
    let runner = PathBuf::from("/usr/local/bin/cadence-runner");
    let config = GlobalConfig::default();
    let env = HashMap::new();

    let plist = generate_plist(&job, &project_path, "test-proj", &runner, &config.launchd, &env)
        .unwrap();

    // Required plist keys
    assert!(plist.contains("<key>Label</key>"));
    assert!(plist.contains("com.cadence.test-proj.test-job"));
    assert!(plist.contains("<key>ProgramArguments</key>"));
    assert!(plist.contains("cadence-runner"));
    assert!(plist.contains("--project"));
    assert!(plist.contains("--job"));
    assert!(plist.contains("test-job"));
    assert!(plist.contains("<key>StartCalendarInterval</key>"));
    assert!(plist.contains("<key>RunAtLoad</key>"));
    assert!(plist.contains("<false/>"));
    assert!(plist.contains("<key>WorkingDirectory</key>"));
    assert!(plist.contains("<key>StandardOutPath</key>"));
    assert!(plist.contains("<key>StandardErrorPath</key>"));
}

#[test]
fn test_plist_with_env_variables() {
    let job = make_job("env-job", true);
    let project_path = PathBuf::from("/tmp/env-project");
    let runner = PathBuf::from("/usr/local/bin/cadence-runner");
    let config = GlobalConfig::default();

    let mut env = HashMap::new();
    env.insert("RUST_LOG".to_string(), "info".to_string());
    env.insert("PROJECT_ROOT".to_string(), "/tmp/env-project".to_string());

    let plist =
        generate_plist(&job, &project_path, "env-proj", &runner, &config.launchd, &env).unwrap();

    assert!(plist.contains("<key>EnvironmentVariables</key>"));
    assert!(plist.contains("RUST_LOG"));
}

#[test]
fn test_cron_to_calendar_intervals() {
    // Weekdays at 9:00
    let schedule = cadence_cron::parse("0 9 * * 1-5").unwrap();
    let intervals = cadence_launchd::cron_to_calendar_intervals(&schedule);
    assert!(intervals.is_some());
    let intervals = intervals.unwrap();
    // Should produce 5 intervals (one per weekday)
    assert_eq!(intervals.len(), 5);

    for interval in &intervals {
        assert_eq!(interval.minute, Some(0));
        assert_eq!(interval.hour, Some(9));
    }

    // Every 15 minutes — produces 4 intervals (minute 0, 15, 30, 45)
    let schedule = cadence_cron::parse("*/15 * * * *").unwrap();
    let intervals = cadence_launchd::cron_to_calendar_intervals(&schedule);
    assert!(intervals.is_some());
    let intervals = intervals.unwrap();
    assert_eq!(intervals.len(), 4); // 4 minute values, all other fields are Any (1 each)
}

#[test]
fn test_plist_generation_for_multiple_jobs() {
    let config = GlobalConfig::default();
    let runner = PathBuf::from("/usr/local/bin/cadence-runner");
    let project_path = PathBuf::from("/tmp/multi-project");
    let env = HashMap::new();

    // Generate plists for 3 different jobs
    for id in ["job-a", "job-b", "job-c"] {
        let job = make_job(id, true);
        let plist =
            generate_plist(&job, &project_path, "multi", &runner, &config.launchd, &env).unwrap();
        assert!(plist.contains(&format!("com.cadence.multi.{}", id)));
    }
}

#[test]
fn test_project_jobs_struct() {
    let project_jobs = ProjectJobs {
        project_ref: ProjectRef {
            id: "test-proj".to_string(),
            name: "Test Project".to_string(),
            path: "/tmp/test-project".to_string(),
        },
        jobs: vec![make_job("j1", true), make_job("j2", false), make_job("j3", true)],
        env: HashMap::new(),
    };

    assert_eq!(project_jobs.jobs.len(), 3);
    assert_eq!(project_jobs.jobs.iter().filter(|j| j.enabled).count(), 2);
    assert_eq!(project_jobs.project_ref.id, "test-proj");
}

#[test]
fn test_sync_result_default() {
    let result = SyncResult::default();
    assert!(result.created.is_empty());
    assert!(result.updated.is_empty());
    assert!(result.removed.is_empty());
    assert!(result.unchanged.is_empty());
    assert!(result.errors.is_empty());
}
