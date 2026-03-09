use std::path::Path;
use std::time::Instant;
use cadence_models::*;
use crate::*;
use crate::chain::OutputChain;
use crate::template::substitute;
use crate::strategy::resolve_strategy;

/// Execute a pipeline sequentially, running each step through the provided
/// `TaskExecutor`. Outputs are chained between steps according to each
/// step's `pass_output_to_next` flag, and `{step-id.output}` template
/// variables are resolved for prompt-type steps.
pub fn execute_pipeline(
    pipeline: &PipelineDefinition,
    default_model: &ClaudeModel,
    project_path: &Path,
    executor: &dyn TaskExecutor,
) -> Result<PipelineResult, PipelineError> {
    let start = Instant::now();
    let mut chain = OutputChain::new();
    let mut step_results = Vec::new();
    let mut last_failed: Option<String> = None;
    let mut any_failed = false;
    let mut previous_output: Option<String> = None;

    if pipeline.steps.is_empty() {
        return Ok(PipelineResult {
            pipeline_id: pipeline.id.clone(),
            status: PipelineStatus::AllSucceeded,
            steps: vec![],
            total_duration: start.elapsed(),
        });
    }

    for (i, step) in pipeline.steps.iter().enumerate() {
        let step_start = Instant::now();
        let model = step.model.unwrap_or(*default_model);

        // Determine stdin for this step (clone to avoid borrowing previous_output)
        let stdin_input: Option<String> = if let Some(ref prev) = previous_output {
            match step.task_type {
                StepTaskType::Command => Some(prev.clone()),
                StepTaskType::Prompt => None, // Prompts use template substitution instead
                StepTaskType::Skill => Some(prev.clone()),
            }
        } else {
            None
        };

        // For prompts, apply template substitution
        let resolved_ref = if step.task_type == StepTaskType::Prompt {
            substitute(&step.task_ref, &chain)
        } else {
            step.task_ref.clone()
        };

        let result = executor.execute_step(
            &step.task_type,
            &resolved_ref,
            &model,
            project_path,
            step.config.as_ref(),
            stdin_input.as_deref(),
        );

        match result {
            Ok(output) => {
                // Store output for chaining
                chain.store(&step.id, &output.stdout);

                // Determine what to pass to next step
                if step.pass_output_to_next && i < pipeline.steps.len() - 1 {
                    previous_output = Some(output.stdout.clone());
                } else {
                    previous_output = None;
                }

                step_results.push(StepResult {
                    step_id: step.id.clone(),
                    step_name: step.name.clone(),
                    status: JobStatus::Success,
                    output: Some(output),
                    error: None,
                    duration: step_start.elapsed(),
                });
            }
            Err(e) => {
                any_failed = true;
                last_failed = Some(step.id.clone());
                previous_output = None; // Chain is broken on failure

                step_results.push(StepResult {
                    step_id: step.id.clone(),
                    step_name: step.name.clone(),
                    status: JobStatus::Failed,
                    output: None,
                    error: Some(e.to_string()),
                    duration: step_start.elapsed(),
                });

                match resolve_strategy(&pipeline.on_failure) {
                    crate::strategy::StrategyAction::StopPipeline => {
                        // Mark remaining steps as skipped
                        for remaining in &pipeline.steps[i + 1..] {
                            step_results.push(StepResult {
                                step_id: remaining.id.clone(),
                                step_name: remaining.name.clone(),
                                status: JobStatus::Skipped,
                                output: None,
                                error: None,
                                duration: std::time::Duration::ZERO,
                            });
                        }
                        return Ok(PipelineResult {
                            pipeline_id: pipeline.id.clone(),
                            status: PipelineStatus::Failed {
                                failed_step: step.id.clone(),
                            },
                            steps: step_results,
                            total_duration: start.elapsed(),
                        });
                    }
                    crate::strategy::StrategyAction::SkipStep => {
                        tracing::warn!("Pipeline step '{}' failed, skipping", step.id);
                        continue;
                    }
                    crate::strategy::StrategyAction::RetryStep { max_attempts } => {
                        let mut retry_success = false;
                        for attempt in 1..=max_attempts {
                            tracing::info!(
                                "Retrying step '{}' (attempt {}/{})",
                                step.id,
                                attempt,
                                max_attempts
                            );
                            let retry_result = executor.execute_step(
                                &step.task_type,
                                &resolved_ref,
                                &model,
                                project_path,
                                step.config.as_ref(),
                                stdin_input.as_deref(),
                            );
                            if let Ok(output) = retry_result {
                                chain.store(&step.id, &output.stdout);
                                if step.pass_output_to_next && i < pipeline.steps.len() - 1 {
                                    previous_output = Some(output.stdout.clone());
                                }
                                // Update the last step result
                                if let Some(last) = step_results.last_mut() {
                                    last.status = JobStatus::Success;
                                    last.output = Some(output);
                                    last.error = None;
                                }
                                retry_success = true;
                                any_failed = false;
                                last_failed = None;
                                break;
                            }
                        }
                        if !retry_success {
                            // Retry exhausted, stop pipeline
                            for remaining in &pipeline.steps[i + 1..] {
                                step_results.push(StepResult {
                                    step_id: remaining.id.clone(),
                                    step_name: remaining.name.clone(),
                                    status: JobStatus::Skipped,
                                    output: None,
                                    error: None,
                                    duration: std::time::Duration::ZERO,
                                });
                            }
                            return Ok(PipelineResult {
                                pipeline_id: pipeline.id.clone(),
                                status: PipelineStatus::Failed {
                                    failed_step: step.id.clone(),
                                },
                                steps: step_results,
                                total_duration: start.elapsed(),
                            });
                        }
                    }
                }
            }
        }
    }

    let status = if any_failed {
        PipelineStatus::PartialFailure {
            failed_step: last_failed.unwrap_or_default(),
        }
    } else {
        PipelineStatus::AllSucceeded
    };

    Ok(PipelineResult {
        pipeline_id: pipeline.id.clone(),
        status,
        steps: step_results,
        total_duration: start.elapsed(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::time::Duration;

    /// A mock executor that records calls and returns configurable results.
    struct MockExecutor {
        /// For each call, pop the front result. If empty, return success.
        results: Mutex<Vec<Result<TaskOutput, PipelineError>>>,
        /// Record every (step_type, task_ref, model) tuple for verification.
        calls: Mutex<Vec<(StepTaskType, String, ClaudeModel, Option<String>)>>,
    }

    impl MockExecutor {
        fn new(results: Vec<Result<TaskOutput, PipelineError>>) -> Self {
            MockExecutor {
                results: Mutex::new(results),
                calls: Mutex::new(Vec::new()),
            }
        }

        fn success_output(stdout: &str) -> TaskOutput {
            TaskOutput {
                stdout: stdout.to_string(),
                stderr: String::new(),
                exit_code: 0,
                duration: Duration::from_millis(10),
            }
        }

        fn calls(&self) -> Vec<(StepTaskType, String, ClaudeModel, Option<String>)> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl TaskExecutor for MockExecutor {
        fn execute_step(
            &self,
            step_type: &StepTaskType,
            task_ref: &str,
            model: &ClaudeModel,
            _project_path: &Path,
            _config: Option<&serde_yaml::Value>,
            stdin: Option<&str>,
        ) -> Result<TaskOutput, PipelineError> {
            self.calls.lock().unwrap().push((
                *step_type,
                task_ref.to_string(),
                *model,
                stdin.map(|s| s.to_string()),
            ));
            let mut results = self.results.lock().unwrap();
            if results.is_empty() {
                Ok(MockExecutor::success_output("default output"))
            } else {
                results.remove(0)
            }
        }
    }

    fn make_step(id: &str, name: &str, task_type: StepTaskType, task_ref: &str) -> PipelineStep {
        PipelineStep {
            id: id.to_string(),
            name: name.to_string(),
            task_type,
            task_ref: task_ref.to_string(),
            model: None,
            config: None,
            pass_output_to_next: false,
        }
    }

    fn make_pipeline(steps: Vec<PipelineStep>, on_failure: FailureStrategy) -> PipelineDefinition {
        PipelineDefinition {
            id: "test-pipeline".to_string(),
            name: "Test Pipeline".to_string(),
            description: String::new(),
            steps,
            on_failure,
            output: OutputConfig::default(),
        }
    }

    #[test]
    fn test_empty_pipeline() {
        let pipeline = make_pipeline(vec![], FailureStrategy::Stop);
        let executor = MockExecutor::new(vec![]);
        let result =
            execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor)
                .unwrap();
        assert!(matches!(result.status, PipelineStatus::AllSucceeded));
        assert!(result.steps.is_empty());
    }

    #[test]
    fn test_all_steps_succeed() {
        let steps = vec![
            make_step("s1", "Step 1", StepTaskType::Command, "echo hello"),
            make_step("s2", "Step 2", StepTaskType::Command, "echo world"),
        ];
        let pipeline = make_pipeline(steps, FailureStrategy::Stop);
        let executor = MockExecutor::new(vec![
            Ok(MockExecutor::success_output("hello")),
            Ok(MockExecutor::success_output("world")),
        ]);

        let result =
            execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor)
                .unwrap();
        assert!(matches!(result.status, PipelineStatus::AllSucceeded));
        assert_eq!(result.steps.len(), 2);
        assert_eq!(result.steps[0].status, JobStatus::Success);
        assert_eq!(result.steps[1].status, JobStatus::Success);
        assert_eq!(
            result.steps[0].output.as_ref().unwrap().stdout,
            "hello"
        );
        assert_eq!(
            result.steps[1].output.as_ref().unwrap().stdout,
            "world"
        );
    }

    #[test]
    fn test_stop_on_failure() {
        let steps = vec![
            make_step("s1", "Step 1", StepTaskType::Command, "echo hello"),
            make_step("s2", "Step 2", StepTaskType::Command, "fail"),
            make_step("s3", "Step 3", StepTaskType::Command, "echo done"),
        ];
        let pipeline = make_pipeline(steps, FailureStrategy::Stop);
        let executor = MockExecutor::new(vec![
            Ok(MockExecutor::success_output("hello")),
            Err(PipelineError::StepFailed {
                step_id: "s2".to_string(),
                message: "command failed".to_string(),
            }),
        ]);

        let result =
            execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor)
                .unwrap();
        match &result.status {
            PipelineStatus::Failed { failed_step } => {
                assert_eq!(failed_step, "s2");
            }
            other => panic!("Expected Failed, got {:?}", other),
        }
        assert_eq!(result.steps.len(), 3);
        assert_eq!(result.steps[0].status, JobStatus::Success);
        assert_eq!(result.steps[1].status, JobStatus::Failed);
        assert_eq!(result.steps[2].status, JobStatus::Skipped);
    }

    #[test]
    fn test_skip_on_failure() {
        let steps = vec![
            make_step("s1", "Step 1", StepTaskType::Command, "fail"),
            make_step("s2", "Step 2", StepTaskType::Command, "echo ok"),
        ];
        let pipeline = make_pipeline(steps, FailureStrategy::Skip);
        let executor = MockExecutor::new(vec![
            Err(PipelineError::StepFailed {
                step_id: "s1".to_string(),
                message: "oops".to_string(),
            }),
            Ok(MockExecutor::success_output("ok")),
        ]);

        let result =
            execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor)
                .unwrap();
        match &result.status {
            PipelineStatus::PartialFailure { failed_step } => {
                assert_eq!(failed_step, "s1");
            }
            other => panic!("Expected PartialFailure, got {:?}", other),
        }
        assert_eq!(result.steps.len(), 2);
        assert_eq!(result.steps[0].status, JobStatus::Failed);
        assert_eq!(result.steps[1].status, JobStatus::Success);
    }

    #[test]
    fn test_output_chaining_between_steps() {
        let mut step1 = make_step("s1", "Step 1", StepTaskType::Command, "echo data");
        step1.pass_output_to_next = true;
        let step2 = make_step("s2", "Step 2", StepTaskType::Command, "process");
        let pipeline = make_pipeline(vec![step1, step2], FailureStrategy::Stop);

        let executor = MockExecutor::new(vec![
            Ok(MockExecutor::success_output("piped data")),
            Ok(MockExecutor::success_output("processed")),
        ]);

        let result =
            execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor)
                .unwrap();
        assert!(matches!(result.status, PipelineStatus::AllSucceeded));

        // Verify step 2 received stdin from step 1
        let calls = executor.calls();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].3, None); // step 1 has no stdin
        assert_eq!(calls[1].3, Some("piped data".to_string())); // step 2 gets step 1 output
    }

    #[test]
    fn test_output_not_chained_without_flag() {
        let step1 = make_step("s1", "Step 1", StepTaskType::Command, "echo data");
        // pass_output_to_next defaults to false
        let step2 = make_step("s2", "Step 2", StepTaskType::Command, "process");
        let pipeline = make_pipeline(vec![step1, step2], FailureStrategy::Stop);

        let executor = MockExecutor::new(vec![
            Ok(MockExecutor::success_output("data")),
            Ok(MockExecutor::success_output("processed")),
        ]);

        execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor).unwrap();

        let calls = executor.calls();
        assert_eq!(calls[1].3, None); // step 2 gets no stdin
    }

    #[test]
    fn test_per_step_model_selection() {
        let mut step1 = make_step("s1", "Step 1", StepTaskType::Skill, "review");
        step1.model = Some(ClaudeModel::Opus);
        let step2 = make_step("s2", "Step 2", StepTaskType::Command, "echo done");
        // step2 has no model override, uses default
        let pipeline = make_pipeline(vec![step1, step2], FailureStrategy::Stop);

        let executor = MockExecutor::new(vec![
            Ok(MockExecutor::success_output("review done")),
            Ok(MockExecutor::success_output("done")),
        ]);

        execute_pipeline(&pipeline, &ClaudeModel::Haiku, Path::new("/tmp"), &executor).unwrap();

        let calls = executor.calls();
        assert_eq!(calls[0].2, ClaudeModel::Opus); // step 1 uses its own model
        assert_eq!(calls[1].2, ClaudeModel::Haiku); // step 2 uses default
    }

    #[test]
    fn test_template_substitution_for_prompts() {
        let mut step1 = make_step("s1", "Fetch", StepTaskType::Command, "curl api");
        step1.pass_output_to_next = true;
        let step2 = make_step(
            "s2",
            "Analyze",
            StepTaskType::Prompt,
            "Analyze this: {s1.output}",
        );
        let pipeline = make_pipeline(vec![step1, step2], FailureStrategy::Stop);

        let executor = MockExecutor::new(vec![
            Ok(MockExecutor::success_output("api response")),
            Ok(MockExecutor::success_output("analysis")),
        ]);

        execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor).unwrap();

        let calls = executor.calls();
        // Prompt step should have its task_ref resolved
        assert_eq!(calls[1].1, "Analyze this: api response");
        // Prompt steps don't receive stdin (they use template substitution)
        assert_eq!(calls[1].3, None);
    }

    #[test]
    fn test_chain_broken_on_failure() {
        let mut step1 = make_step("s1", "Step 1", StepTaskType::Command, "echo data");
        step1.pass_output_to_next = true;
        let mut step2 = make_step("s2", "Step 2", StepTaskType::Command, "fail");
        step2.pass_output_to_next = true;
        let step3 = make_step("s3", "Step 3", StepTaskType::Command, "process");
        let pipeline = make_pipeline(vec![step1, step2, step3], FailureStrategy::Skip);

        let executor = MockExecutor::new(vec![
            Ok(MockExecutor::success_output("data")),
            Err(PipelineError::StepFailed {
                step_id: "s2".to_string(),
                message: "fail".to_string(),
            }),
            Ok(MockExecutor::success_output("processed")),
        ]);

        execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor).unwrap();

        let calls = executor.calls();
        // Step 3 should not have received stdin since step 2 failed
        assert_eq!(calls[2].3, None);
    }

    #[test]
    fn test_retry_on_failure_succeeds() {
        let steps = vec![make_step("s1", "Step 1", StepTaskType::Command, "flaky")];
        let pipeline = make_pipeline(steps, FailureStrategy::Retry);

        // First call fails, first retry (second call) succeeds
        let executor = MockExecutor::new(vec![
            Err(PipelineError::StepFailed {
                step_id: "s1".to_string(),
                message: "transient".to_string(),
            }),
            Ok(MockExecutor::success_output("recovered")),
        ]);

        let result =
            execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor)
                .unwrap();
        assert!(matches!(result.status, PipelineStatus::AllSucceeded));
        assert_eq!(result.steps.len(), 1);
        assert_eq!(result.steps[0].status, JobStatus::Success);
        assert_eq!(
            result.steps[0].output.as_ref().unwrap().stdout,
            "recovered"
        );
    }

    #[test]
    fn test_retry_exhausted_stops_pipeline() {
        let steps = vec![
            make_step("s1", "Step 1", StepTaskType::Command, "always-fail"),
            make_step("s2", "Step 2", StepTaskType::Command, "echo done"),
        ];
        let pipeline = make_pipeline(steps, FailureStrategy::Retry);

        // Initial call + 3 retries = 4 failures total
        let executor = MockExecutor::new(vec![
            Err(PipelineError::StepFailed {
                step_id: "s1".to_string(),
                message: "fail1".to_string(),
            }),
            Err(PipelineError::StepFailed {
                step_id: "s1".to_string(),
                message: "fail2".to_string(),
            }),
            Err(PipelineError::StepFailed {
                step_id: "s1".to_string(),
                message: "fail3".to_string(),
            }),
            Err(PipelineError::StepFailed {
                step_id: "s1".to_string(),
                message: "fail4".to_string(),
            }),
        ]);

        let result =
            execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor)
                .unwrap();
        match &result.status {
            PipelineStatus::Failed { failed_step } => {
                assert_eq!(failed_step, "s1");
            }
            other => panic!("Expected Failed, got {:?}", other),
        }
        // s1 failed, s2 skipped
        assert_eq!(result.steps.len(), 2);
        assert_eq!(result.steps[0].status, JobStatus::Failed);
        assert_eq!(result.steps[1].status, JobStatus::Skipped);
    }

    #[test]
    fn test_pipeline_result_has_correct_id() {
        let pipeline = make_pipeline(vec![], FailureStrategy::Stop);
        let executor = MockExecutor::new(vec![]);
        let result =
            execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor)
                .unwrap();
        assert_eq!(result.pipeline_id, "test-pipeline");
    }

    #[test]
    fn test_single_step_pipeline() {
        let steps = vec![make_step("only", "Only Step", StepTaskType::Command, "echo hi")];
        let pipeline = make_pipeline(steps, FailureStrategy::Stop);
        let executor = MockExecutor::new(vec![Ok(MockExecutor::success_output("hi"))]);

        let result =
            execute_pipeline(&pipeline, &ClaudeModel::Sonnet, Path::new("/tmp"), &executor)
                .unwrap();
        assert!(matches!(result.status, PipelineStatus::AllSucceeded));
        assert_eq!(result.steps.len(), 1);
        assert_eq!(result.steps[0].step_id, "only");
        assert_eq!(result.steps[0].step_name, "Only Step");
    }
}
