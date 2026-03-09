use std::path::Path;
use chrono::Utc;
use cadence_models::*;
use cadence_config::ResolvedJobConfig;
use crate::RunnerError;

pub async fn execute_job(
    project_path: &Path,
    job_id: &str,
    interactive: bool,
    dry_run: bool,
    _verbose: bool,
) -> Result<JobResult, RunnerError> {
    let started_at = Utc::now();

    // 1. Load configs
    let global_config = cadence_config::load_global_config()?;
    let project_config = cadence_config::load_project_config(project_path)?;
    let job = cadence_config::load_job(project_path, job_id)?;

    // 2. Resolve effective config
    let resolved = cadence_config::resolve::resolve_job_config(&global_config, &project_config, &job)?;

    // 3. Dry run - just print what would execute
    if dry_run {
        println!("=== Dry Run ===");
        println!("Job: {} ({})", job.name, job.id);
        println!("Project: {}", project_config.name);
        println!("Model: {}", resolved.model);
        println!("Mode: {}", resolved.mode);
        println!("Timeout: {}s", resolved.timeout_seconds);
        println!("Retry: {} attempts", resolved.retry_count);
        println!("Task: {:?}", job.task);
        println!("Claude binary: {}", resolved.claude_binary);
        return Ok(JobResult {
            job_id: job_id.to_string(),
            project_id: project_config.name.clone(),
            status: JobStatus::Success,
            started_at,
            finished_at: Some(Utc::now()),
            duration_ms: Some(0),
            exit_code: Some(0),
            stdout_path: None,
            stderr_path: None,
            result_path: None,
            error_message: None,
            attempt: 0,
        });
    }

    // 4. Check mode - terminal mode overrides
    let effective_mode = if interactive { ExecMode::Terminal } else { resolved.mode };

    // 5. Execute with retry
    let task_result = crate::retry::with_retry(
        resolved.retry_count,
        std::time::Duration::from_secs(resolved.retry_delay_seconds),
        job_id,
        || {
            execute_task(
                &job.task,
                &resolved,
                project_path,
                effective_mode,
                None,
            )
        },
    ).await;

    let log_dir = project_path.join(".cadence").join("logs");

    match task_result {
        Ok(task_output) => {
            // 6. Write output files
            let stdout_path = if !task_output.stdout.is_empty() {
                cadence_logger::file::write_stdout(&log_dir, job_id, &task_output.stdout).ok()
            } else {
                None
            };
            let stderr_path = if !task_output.stderr.is_empty() {
                cadence_logger::file::write_stderr(&log_dir, job_id, &task_output.stderr).ok()
            } else {
                None
            };

            // 7. Write result file
            let result_path = if job.output.save_result {
                crate::output::write_result(project_path, job_id, &task_output, &job.output).ok()
            } else {
                None
            };

            let finished_at = Utc::now();
            let duration = finished_at - started_at;
            let job_result = JobResult {
                job_id: job_id.to_string(),
                project_id: project_config.name.clone(),
                status: if task_output.exit_code == 0 { JobStatus::Success } else { JobStatus::Failed },
                started_at,
                finished_at: Some(finished_at),
                duration_ms: Some(duration.num_milliseconds() as u64),
                exit_code: Some(task_output.exit_code),
                stdout_path,
                stderr_path,
                result_path,
                error_message: if task_output.exit_code != 0 {
                    Some(task_output.stderr.clone())
                } else {
                    None
                },
                attempt: 1,
            };

            // 8. Write job result to logs
            let _ = cadence_logger::write_job_result(&log_dir, job_id, &job_result);

            // 9. Send notification
            let should_notify = |triggers: &[NotifyTrigger], status: &JobStatus| -> bool {
                triggers.iter().any(|t| match (t, status) {
                    (NotifyTrigger::Success, JobStatus::Success) => true,
                    (NotifyTrigger::Failure, JobStatus::Failed) => true,
                    _ => false,
                })
            };

            if should_notify(&resolved.notify_on, &job_result.status) {
                let message = if job_result.status == JobStatus::Success {
                    format!("Completed in {}ms", job_result.duration_ms.unwrap_or(0))
                } else {
                    job_result.error_message.clone().unwrap_or_else(|| "Unknown error".to_string())
                };
                let _ = cadence_notify::notify(
                    &resolved.notification_method,
                    &job.name,
                    &job_result.status,
                    &message,
                );
            }

            Ok(job_result)
        }
        Err(e) => {
            let finished_at = Utc::now();
            let duration = finished_at - started_at;
            let job_result = JobResult {
                job_id: job_id.to_string(),
                project_id: project_config.name.clone(),
                status: match &e {
                    RunnerError::Timeout { .. } => JobStatus::TimedOut,
                    _ => JobStatus::Failed,
                },
                started_at,
                finished_at: Some(finished_at),
                duration_ms: Some(duration.num_milliseconds() as u64),
                exit_code: None,
                stdout_path: None,
                stderr_path: None,
                result_path: None,
                error_message: Some(e.to_string()),
                attempt: resolved.retry_count + 1,
            };

            let _ = cadence_logger::write_job_result(&log_dir, job_id, &job_result);

            // Notify on failure
            if resolved.notify_on.contains(&NotifyTrigger::Failure) {
                let _ = cadence_notify::notify(
                    &resolved.notification_method,
                    &job.name,
                    &JobStatus::Failed,
                    &e.to_string(),
                );
            }

            Err(e)
        }
    }
}

pub async fn execute_task(
    task: &TaskRef,
    resolved: &ResolvedJobConfig,
    project_path: &Path,
    mode: ExecMode,
    stdin_input: Option<&str>,
) -> Result<cadence_pipeline::TaskOutput, RunnerError> {
    // Terminal mode
    if mode == ExecMode::Terminal {
        let cmd = build_command_string(task, resolved, project_path);
        return crate::terminal::execute_in_terminal(&cmd, &resolved.terminal_app).await;
    }

    // Headless mode
    match task {
        TaskRef::Skill { skill_ref, config } => {
            crate::skill::execute_skill(skill_ref, config.as_ref(), resolved, project_path).await
        }
        TaskRef::Prompt { prompt_ref } => {
            crate::prompt::execute_prompt(prompt_ref, resolved, project_path, stdin_input).await
        }
        TaskRef::Command { command_ref, working_dir, shell } => {
            let work_dir = working_dir.as_ref()
                .map(|d| {
                    let expanded = cadence_config::resolve::expand_tilde(d);
                    std::path::PathBuf::from(expanded)
                })
                .unwrap_or_else(|| project_path.to_path_buf());
            crate::command::execute_command(command_ref, shell, &work_dir, &resolved.env, stdin_input).await
        }
        TaskRef::Pipeline { pipeline_ref } => {
            let pipeline = cadence_config::load_pipeline(project_path, pipeline_ref)?;

            // Create a TaskExecutor implementation
            let exec = RunnerTaskExecutor {
                resolved: resolved.clone(),
            };

            let result = cadence_pipeline::executor::execute_pipeline(
                &pipeline,
                &resolved.model,
                project_path,
                &exec,
            ).map_err(RunnerError::Pipeline)?;

            // Combine step outputs
            let mut combined_stdout = String::new();
            let mut combined_stderr = String::new();
            for step in &result.steps {
                if let Some(ref output) = step.output {
                    combined_stdout.push_str(&format!("=== Step: {} ===\n{}\n", step.step_name, output.stdout));
                    if !output.stderr.is_empty() {
                        combined_stderr.push_str(&format!("=== Step: {} ===\n{}\n", step.step_name, output.stderr));
                    }
                }
            }

            let status_code = match result.status {
                cadence_pipeline::PipelineStatus::AllSucceeded => 0,
                _ => 1,
            };

            Ok(cadence_pipeline::TaskOutput {
                stdout: combined_stdout,
                stderr: combined_stderr,
                exit_code: status_code,
                duration: result.total_duration,
            })
        }
    }
}

fn build_command_string(task: &TaskRef, resolved: &ResolvedJobConfig, project_path: &Path) -> String {
    let cd_prefix = format!("cd {} && ", shell_escape(project_path.to_str().unwrap_or(".")));
    match task {
        TaskRef::Skill { skill_ref, .. } => {
            let skill_path = cadence_project::resolve::resolve_skill(project_path, skill_ref)
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| skill_ref.to_string());
            // Interactive: launch Claude with the skill in the project dir
            format!("{}{} --model {} --dangerously-skip-permissions {}",
                cd_prefix, resolved.claude_binary, resolved.model.cli_value(), shell_escape(&skill_path))
        }
        TaskRef::Prompt { prompt_ref } => {
            // Resolve prompt file content, then launch Claude interactively.
            // Use `echo ... | claude` so it runs as a conversation with full
            // streaming/thinking visible in the terminal window.
            let prompt_text = cadence_project::resolve::resolve_prompt(project_path, prompt_ref)
                .unwrap_or_else(|_| prompt_ref.to_string());
            format!("{}echo {} | {} --model {} --dangerously-skip-permissions --verbose",
                cd_prefix, shell_escape(&prompt_text), resolved.claude_binary, resolved.model.cli_value())
        }
        TaskRef::Command { command_ref, working_dir, .. } => {
            let work_dir = working_dir.as_deref().unwrap_or(project_path.to_str().unwrap_or("."));
            format!("cd {} && {}", shell_escape(work_dir), command_ref)
        }
        TaskRef::Pipeline { pipeline_ref } => {
            // Load the pipeline and chain step commands
            if let Ok(pipeline) = cadence_config::load_pipeline(project_path, pipeline_ref) {
                let step_cmds: Vec<String> = pipeline.steps.iter().map(|step| {
                    let model = step.model.unwrap_or(resolved.model);
                    match step.task_type {
                        cadence_models::StepTaskType::Command => {
                            format!("echo '=== {} ===' && {}", step.name, step.task_ref)
                        }
                        cadence_models::StepTaskType::Prompt => {
                            let prompt_text = cadence_project::resolve::resolve_prompt(project_path, &step.task_ref)
                                .unwrap_or_else(|_| step.task_ref.clone());
                            format!("echo '=== {} ===' && echo {} | {} --model {} --dangerously-skip-permissions --verbose",
                                step.name, shell_escape(&prompt_text), resolved.claude_binary, model.cli_value())
                        }
                        cadence_models::StepTaskType::Skill => {
                            let skill_path = cadence_project::resolve::resolve_skill(project_path, &step.task_ref)
                                .map(|p| p.display().to_string())
                                .unwrap_or_else(|_| step.task_ref.clone());
                            format!("echo '=== {} ===' && {} --model {} --dangerously-skip-permissions {}",
                                step.name, resolved.claude_binary, model.cli_value(), shell_escape(&skill_path))
                        }
                    }
                }).collect();
                format!("{}{}", cd_prefix, step_cmds.join(" && "))
            } else {
                format!("{}echo 'Error: Pipeline {} not found'", cd_prefix, pipeline_ref)
            }
        }
    }
}

/// Shell-escape a string for safe embedding in a command line.
fn shell_escape(s: &str) -> String {
    // Use single quotes, escaping any existing single quotes
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// TaskExecutor implementation that uses the runner's execution functions.
struct RunnerTaskExecutor {
    resolved: ResolvedJobConfig,
}

impl cadence_pipeline::TaskExecutor for RunnerTaskExecutor {
    fn execute_step(
        &self,
        step_type: &cadence_models::StepTaskType,
        task_ref: &str,
        model: &cadence_models::ClaudeModel,
        project_path: &Path,
        config: Option<&serde_yaml::Value>,
        stdin: Option<&str>,
    ) -> Result<cadence_pipeline::TaskOutput, cadence_pipeline::PipelineError> {
        let rt = tokio::runtime::Handle::current();

        let mut step_resolved = self.resolved.clone();
        step_resolved.model = *model;

        rt.block_on(async {
            match step_type {
                cadence_models::StepTaskType::Skill => {
                    crate::skill::execute_skill(task_ref, config, &step_resolved, project_path)
                        .await
                        .map_err(|e| cadence_pipeline::PipelineError::RunnerError(e.to_string()))
                }
                cadence_models::StepTaskType::Prompt => {
                    crate::prompt::execute_prompt(task_ref, &step_resolved, project_path, stdin)
                        .await
                        .map_err(|e| cadence_pipeline::PipelineError::RunnerError(e.to_string()))
                }
                cadence_models::StepTaskType::Command => {
                    let work_dir = project_path.to_path_buf();
                    crate::command::execute_command(task_ref, "/bin/bash", &work_dir, &step_resolved.env, stdin)
                        .await
                        .map_err(|e| cadence_pipeline::PipelineError::RunnerError(e.to_string()))
                }
            }
        })
    }
}
