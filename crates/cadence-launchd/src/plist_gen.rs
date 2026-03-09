use std::path::{Path, PathBuf};
use cadence_models::JobDefinition;
use cadence_config::global::LaunchdConfig;
use crate::{LaunchdError, calendar};

/// Generate the launchd label for a job.
pub fn label_for_job(prefix: &str, project_id: &str, job_id: &str) -> String {
    format!("{}.{}.{}", prefix, project_id, job_id)
}

/// Expand tilde in paths to absolute home directory.
fn expand_tilde(path: &str) -> String {
    if path.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            return format!("{}{}", home.display(), &path[1..]);
        }
    }
    path.to_string()
}

/// Generate a plist XML string for a job.
pub fn generate_plist(
    job: &JobDefinition,
    project_path: &Path,
    project_id: &str,
    runner_binary: &Path,
    config: &LaunchdConfig,
    env: &std::collections::HashMap<String, String>,
) -> Result<String, LaunchdError> {
    let label = label_for_job(&config.label_prefix, project_id, &job.id);
    let project_path_str = project_path.display().to_string();
    let runner_path_str = runner_binary.display().to_string();

    let log_dir = project_path.join(".cadence").join("logs").join(&job.id);
    let stdout_log = log_dir.join("launchd.stdout.log");
    let stderr_log = log_dir.join("launchd.stderr.log");

    // Parse cron and generate calendar intervals
    let schedule = cadence_cron::parse(&job.cron)
        .map_err(|e| LaunchdError::Cron(e.to_string()))?;

    let calendar_intervals = calendar::cron_to_calendar_intervals(&schedule);

    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\"\n");
    xml.push_str("  \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n");
    xml.push_str("<plist version=\"1.0\">\n");
    xml.push_str("<dict>\n");

    // Label
    xml.push_str("    <key>Label</key>\n");
    xml.push_str(&format!("    <string>{}</string>\n", label));

    // ProgramArguments
    xml.push_str("    <key>ProgramArguments</key>\n");
    xml.push_str("    <array>\n");
    xml.push_str(&format!("        <string>{}</string>\n", runner_path_str));
    xml.push_str("        <string>--project</string>\n");
    xml.push_str(&format!("        <string>{}</string>\n", project_path_str));
    xml.push_str("        <string>--job</string>\n");
    xml.push_str(&format!("        <string>{}</string>\n", job.id));
    xml.push_str("    </array>\n");

    // Schedule
    match calendar_intervals {
        Some(intervals) if !intervals.is_empty() => {
            xml.push_str("    <key>StartCalendarInterval</key>\n");
            if intervals.len() == 1 {
                xml.push_str("    <dict>\n");
                write_calendar_dict(&mut xml, &intervals[0], "        ");
                xml.push_str("    </dict>\n");
            } else {
                xml.push_str("    <array>\n");
                for interval in &intervals {
                    xml.push_str("        <dict>\n");
                    write_calendar_dict(&mut xml, interval, "            ");
                    xml.push_str("        </dict>\n");
                }
                xml.push_str("    </array>\n");
            }
        }
        _ => {
            // Fallback: run every minute, let runner check cron match
            xml.push_str("    <key>StartInterval</key>\n");
            xml.push_str("    <integer>60</integer>\n");
        }
    }

    // Stdout/stderr paths
    xml.push_str("    <key>StandardOutPath</key>\n");
    xml.push_str(&format!("    <string>{}</string>\n", stdout_log.display()));
    xml.push_str("    <key>StandardErrorPath</key>\n");
    xml.push_str(&format!("    <string>{}</string>\n", stderr_log.display()));

    // Working directory
    xml.push_str("    <key>WorkingDirectory</key>\n");
    xml.push_str(&format!("    <string>{}</string>\n", project_path_str));

    // Environment variables
    let mut all_env = env.clone();
    // Always set HOME and PATH for launchd
    if let Some(home) = dirs::home_dir() {
        all_env.entry("HOME".to_string())
            .or_insert_with(|| home.display().to_string());
    }
    all_env.entry("PATH".to_string())
        .or_insert_with(|| "/usr/local/bin:/usr/bin:/bin:/opt/homebrew/bin".to_string());

    if !all_env.is_empty() {
        xml.push_str("    <key>EnvironmentVariables</key>\n");
        xml.push_str("    <dict>\n");
        let mut sorted_keys: Vec<&String> = all_env.keys().collect();
        sorted_keys.sort();
        for key in sorted_keys {
            let value = &all_env[key];
            xml.push_str(&format!("        <key>{}</key>\n", key));
            xml.push_str(&format!("        <string>{}</string>\n", value));
        }
        xml.push_str("    </dict>\n");
    }

    // RunAtLoad = false
    xml.push_str("    <key>RunAtLoad</key>\n");
    xml.push_str("    <false/>\n");

    // Nice priority
    xml.push_str("    <key>Nice</key>\n");
    xml.push_str("    <integer>5</integer>\n");

    // Timeout
    xml.push_str("    <key>TimeOut</key>\n");
    xml.push_str(&format!("    <integer>{}</integer>\n", job.timeout_seconds));

    // AbandonProcessGroup
    xml.push_str("    <key>AbandonProcessGroup</key>\n");
    xml.push_str("    <false/>\n");

    xml.push_str("</dict>\n");
    xml.push_str("</plist>\n");

    Ok(xml)
}

fn write_calendar_dict(xml: &mut String, interval: &calendar::CalendarInterval, indent: &str) {
    if let Some(minute) = interval.minute {
        xml.push_str(&format!("{}<key>Minute</key>\n", indent));
        xml.push_str(&format!("{}<integer>{}</integer>\n", indent, minute));
    }
    if let Some(hour) = interval.hour {
        xml.push_str(&format!("{}<key>Hour</key>\n", indent));
        xml.push_str(&format!("{}<integer>{}</integer>\n", indent, hour));
    }
    if let Some(day) = interval.day {
        xml.push_str(&format!("{}<key>Day</key>\n", indent));
        xml.push_str(&format!("{}<integer>{}</integer>\n", indent, day));
    }
    if let Some(month) = interval.month {
        xml.push_str(&format!("{}<key>Month</key>\n", indent));
        xml.push_str(&format!("{}<integer>{}</integer>\n", indent, month));
    }
    if let Some(weekday) = interval.weekday {
        xml.push_str(&format!("{}<key>Weekday</key>\n", indent));
        xml.push_str(&format!("{}<integer>{}</integer>\n", indent, weekday));
    }
}

/// Write a plist file to the configured plist directory.
pub fn write_plist(
    job: &JobDefinition,
    project_path: &Path,
    project_id: &str,
    runner_binary: &Path,
    config: &LaunchdConfig,
    env: &std::collections::HashMap<String, String>,
) -> Result<PathBuf, LaunchdError> {
    let plist_dir = PathBuf::from(expand_tilde(&config.plist_dir));
    std::fs::create_dir_all(&plist_dir)?;

    let label = label_for_job(&config.label_prefix, project_id, &job.id);
    let plist_path = plist_dir.join(format!("{}.plist", label));

    // Also create log directory
    let log_dir = project_path.join(".cadence").join("logs").join(&job.id);
    std::fs::create_dir_all(&log_dir)?;

    let xml = generate_plist(job, project_path, project_id, runner_binary, config, env)?;
    std::fs::write(&plist_path, xml)?;

    Ok(plist_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadence_models::TaskRef;
    use std::collections::HashMap;

    fn test_job(id: &str, cron: &str) -> JobDefinition {
        JobDefinition {
            id: id.to_string(),
            name: format!("Test {}", id),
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
            output: Default::default(),
        }
    }

    #[test]
    fn test_label_for_job_format() {
        let label = label_for_job("com.cadence", "my-project", "daily-report");
        assert_eq!(label, "com.cadence.my-project.daily-report");
    }

    #[test]
    fn test_label_for_job_custom_prefix() {
        let label = label_for_job("org.example", "proj", "job1");
        assert_eq!(label, "org.example.proj.job1");
    }

    #[test]
    fn test_expand_tilde_with_home() {
        let expanded = expand_tilde("~/Library/LaunchAgents");
        assert!(!expanded.starts_with("~/"));
        assert!(expanded.ends_with("/Library/LaunchAgents"));
    }

    #[test]
    fn test_expand_tilde_absolute_unchanged() {
        let path = "/usr/local/bin";
        assert_eq!(expand_tilde(path), path);
    }

    #[test]
    fn test_expand_tilde_relative_unchanged() {
        let path = "relative/path";
        assert_eq!(expand_tilde(path), path);
    }

    #[test]
    fn test_generate_plist_valid_xml() {
        let job = test_job("test-job", "0 9 * * *");
        let project_path = Path::new("/Users/dev/my-project");
        let runner = Path::new("/usr/local/bin/cadence-runner");
        let config = LaunchdConfig::default();
        let env = HashMap::new();

        let xml = generate_plist(&job, project_path, "proj1", runner, &config, &env).unwrap();

        assert!(xml.starts_with("<?xml version=\"1.0\""));
        assert!(xml.contains("<plist version=\"1.0\">"));
        assert!(xml.contains("</plist>"));
    }

    #[test]
    fn test_generate_plist_correct_label() {
        let job = test_job("daily-report", "0 9 * * *");
        let project_path = Path::new("/Users/dev/my-project");
        let runner = Path::new("/usr/local/bin/cadence-runner");
        let config = LaunchdConfig::default();
        let env = HashMap::new();

        let xml = generate_plist(&job, project_path, "proj1", runner, &config, &env).unwrap();

        assert!(xml.contains("<key>Label</key>"));
        assert!(xml.contains("<string>com.cadence.proj1.daily-report</string>"));
    }

    #[test]
    fn test_generate_plist_program_arguments() {
        let job = test_job("my-job", "0 9 * * *");
        let project_path = Path::new("/Users/dev/project");
        let runner = Path::new("/usr/local/bin/cadence-runner");
        let config = LaunchdConfig::default();
        let env = HashMap::new();

        let xml = generate_plist(&job, project_path, "p1", runner, &config, &env).unwrap();

        assert!(xml.contains("<key>ProgramArguments</key>"));
        assert!(xml.contains("<string>/usr/local/bin/cadence-runner</string>"));
        assert!(xml.contains("<string>--project</string>"));
        assert!(xml.contains("<string>/Users/dev/project</string>"));
        assert!(xml.contains("<string>--job</string>"));
        assert!(xml.contains("<string>my-job</string>"));
    }

    #[test]
    fn test_generate_plist_calendar_interval_single() {
        let job = test_job("job1", "0 9 * * *");
        let project_path = Path::new("/tmp/project");
        let runner = Path::new("/usr/local/bin/runner");
        let config = LaunchdConfig::default();
        let env = HashMap::new();

        let xml = generate_plist(&job, project_path, "p1", runner, &config, &env).unwrap();

        // Single interval should be a dict, not array
        assert!(xml.contains("<key>StartCalendarInterval</key>"));
        // Should have Minute and Hour
        assert!(xml.contains("<key>Minute</key>"));
        assert!(xml.contains("<integer>0</integer>"));
        assert!(xml.contains("<key>Hour</key>"));
        assert!(xml.contains("<integer>9</integer>"));
    }

    #[test]
    fn test_generate_plist_no_tilde_in_paths() {
        let job = test_job("job1", "0 9 * * *");
        let project_path = Path::new("/Users/dev/project");
        let runner = Path::new("/usr/local/bin/runner");
        let config = LaunchdConfig::default();
        let env = HashMap::new();

        let xml = generate_plist(&job, project_path, "p1", runner, &config, &env).unwrap();

        // The plist XML itself should not contain tildes in path values
        // (project_path and runner are already absolute; env HOME is expanded)
        for line in xml.lines() {
            if line.contains("<string>") && !line.contains("<key>") {
                // Extract value between <string> tags
                if let Some(start) = line.find("<string>") {
                    if let Some(end) = line.find("</string>") {
                        let value = &line[start + 8..end];
                        assert!(
                            !value.starts_with("~/"),
                            "Found tilde path in plist: {}",
                            value
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn test_generate_plist_timeout() {
        let mut job = test_job("job1", "0 9 * * *");
        job.timeout_seconds = 300;
        let project_path = Path::new("/tmp/project");
        let runner = Path::new("/usr/local/bin/runner");
        let config = LaunchdConfig::default();
        let env = HashMap::new();

        let xml = generate_plist(&job, project_path, "p1", runner, &config, &env).unwrap();

        assert!(xml.contains("<key>TimeOut</key>"));
        assert!(xml.contains("<integer>300</integer>"));
    }

    #[test]
    fn test_generate_plist_run_at_load_false() {
        let job = test_job("job1", "0 9 * * *");
        let project_path = Path::new("/tmp/project");
        let runner = Path::new("/usr/local/bin/runner");
        let config = LaunchdConfig::default();
        let env = HashMap::new();

        let xml = generate_plist(&job, project_path, "p1", runner, &config, &env).unwrap();

        assert!(xml.contains("<key>RunAtLoad</key>"));
        assert!(xml.contains("<false/>"));
    }

    #[test]
    fn test_generate_plist_env_vars() {
        let job = test_job("job1", "0 9 * * *");
        let project_path = Path::new("/tmp/project");
        let runner = Path::new("/usr/local/bin/runner");
        let config = LaunchdConfig::default();
        let mut env = HashMap::new();
        env.insert("API_KEY".to_string(), "secret123".to_string());

        let xml = generate_plist(&job, project_path, "p1", runner, &config, &env).unwrap();

        assert!(xml.contains("<key>EnvironmentVariables</key>"));
        assert!(xml.contains("<key>API_KEY</key>"));
        assert!(xml.contains("<string>secret123</string>"));
        // Should also have HOME and PATH
        assert!(xml.contains("<key>HOME</key>"));
        assert!(xml.contains("<key>PATH</key>"));
    }

    #[test]
    fn test_generate_plist_working_directory() {
        let job = test_job("job1", "0 9 * * *");
        let project_path = Path::new("/Users/dev/my-project");
        let runner = Path::new("/usr/local/bin/runner");
        let config = LaunchdConfig::default();
        let env = HashMap::new();

        let xml = generate_plist(&job, project_path, "p1", runner, &config, &env).unwrap();

        assert!(xml.contains("<key>WorkingDirectory</key>"));
        assert!(xml.contains("<string>/Users/dev/my-project</string>"));
    }

    #[test]
    fn test_generate_plist_invalid_cron() {
        let job = test_job("job1", "bad cron");
        let project_path = Path::new("/tmp/project");
        let runner = Path::new("/usr/local/bin/runner");
        let config = LaunchdConfig::default();
        let env = HashMap::new();

        let result = generate_plist(&job, project_path, "p1", runner, &config, &env);
        assert!(result.is_err());
        match result.unwrap_err() {
            LaunchdError::Cron(_) => {}
            other => panic!("Expected Cron error, got {:?}", other),
        }
    }

    #[test]
    fn test_generate_plist_log_paths_absolute() {
        let job = test_job("job1", "0 9 * * *");
        let project_path = Path::new("/Users/dev/project");
        let runner = Path::new("/usr/local/bin/runner");
        let config = LaunchdConfig::default();
        let env = HashMap::new();

        let xml = generate_plist(&job, project_path, "p1", runner, &config, &env).unwrap();

        assert!(xml.contains("<key>StandardOutPath</key>"));
        assert!(xml.contains("/Users/dev/project/.cadence/logs/job1/launchd.stdout.log"));
        assert!(xml.contains("<key>StandardErrorPath</key>"));
        assert!(xml.contains("/Users/dev/project/.cadence/logs/job1/launchd.stderr.log"));
    }

    #[test]
    fn test_write_plist_creates_file() {
        let tmp = std::env::temp_dir().join("cadence-test-plist");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let plist_dir = tmp.join("plists");
        let project_dir = tmp.join("project");
        std::fs::create_dir_all(&project_dir).unwrap();

        let job = test_job("test-write", "0 9 * * *");
        let runner = Path::new("/usr/local/bin/runner");
        let config = LaunchdConfig {
            plist_dir: plist_dir.display().to_string(),
            label_prefix: "com.test".to_string(),
        };
        let env = HashMap::new();

        let result = write_plist(&job, &project_dir, "proj", runner, &config, &env).unwrap();

        assert!(result.exists());
        assert_eq!(
            result.file_name().unwrap().to_str().unwrap(),
            "com.test.proj.test-write.plist"
        );

        // Verify log directory was created
        let log_dir = project_dir.join(".cadence").join("logs").join("test-write");
        assert!(log_dir.exists());

        // Clean up
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
