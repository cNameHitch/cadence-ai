/// Integration test: Pipeline execution end-to-end
///
/// Tests pipeline creation, output chaining, template substitution,
/// and failure strategies using the actual pipeline executor API.
use std::path::Path;
use std::time::Duration;

use cadence_models::*;
use cadence_pipeline::*;
use cadence_pipeline::executor::execute_pipeline;

struct MockExecutor;

impl TaskExecutor for MockExecutor {
    fn execute_step(
        &self,
        step_type: &StepTaskType,
        task_ref: &str,
        _model: &ClaudeModel,
        _project_path: &Path,
        _config: Option<&serde_yaml::Value>,
        stdin: Option<&str>,
    ) -> Result<TaskOutput, PipelineError> {
        match step_type {
            StepTaskType::Command => {
                let mut output = task_ref.to_string();
                if let Some(prev) = stdin {
                    output = format!("{}\nPIPED: {}", output, prev);
                }
                Ok(TaskOutput {
                    stdout: output,
                    stderr: String::new(),
                    exit_code: 0,
                    duration: Duration::from_millis(50),
                })
            }
            StepTaskType::Prompt => {
                Ok(TaskOutput {
                    stdout: format!("AI response for: {}", task_ref),
                    stderr: String::new(),
                    exit_code: 0,
                    duration: Duration::from_millis(200),
                })
            }
            StepTaskType::Skill => {
                Ok(TaskOutput {
                    stdout: format!("Skill output for: {}", task_ref),
                    stderr: String::new(),
                    exit_code: 0,
                    duration: Duration::from_millis(150),
                })
            }
        }
    }
}

struct FailingExecutor {
    fail_step: String,
}

impl TaskExecutor for FailingExecutor {
    fn execute_step(
        &self,
        _step_type: &StepTaskType,
        _task_ref: &str,
        _model: &ClaudeModel,
        _project_path: &Path,
        _config: Option<&serde_yaml::Value>,
        _stdin: Option<&str>,
    ) -> Result<TaskOutput, PipelineError> {
        if _task_ref.contains(&self.fail_step) || _task_ref == self.fail_step {
            Err(PipelineError::StepFailed {
                step_id: self.fail_step.clone(),
                message: "Simulated failure".to_string(),
            })
        } else {
            Ok(TaskOutput {
                stdout: format!("OK: {}", _task_ref),
                stderr: String::new(),
                exit_code: 0,
                duration: Duration::from_millis(10),
            })
        }
    }
}

fn make_3step_pipeline() -> PipelineDefinition {
    PipelineDefinition {
        id: "test-pipeline".to_string(),
        name: "Test Pipeline".to_string(),
        description: "3-step test pipeline".to_string(),
        steps: vec![
            PipelineStep {
                id: "s1".to_string(),
                name: "Step 1 - Gather".to_string(),
                task_type: StepTaskType::Command,
                task_ref: "echo gather-data".to_string(),
                model: None,
                config: None,
                pass_output_to_next: true,
            },
            PipelineStep {
                id: "s2".to_string(),
                name: "Step 2 - Process".to_string(),
                task_type: StepTaskType::Command,
                task_ref: "echo process".to_string(),
                model: Some(ClaudeModel::Haiku),
                config: None,
                pass_output_to_next: true,
            },
            PipelineStep {
                id: "s3".to_string(),
                name: "Step 3 - Summarize".to_string(),
                task_type: StepTaskType::Prompt,
                task_ref: "Summarize: {s1.output} and {s2.output}".to_string(),
                model: Some(ClaudeModel::Opus),
                config: None,
                pass_output_to_next: false,
            },
        ],
        on_failure: FailureStrategy::Stop,
        output: OutputConfig::default(),
    }
}

#[test]
fn test_pipeline_3step_execution() {
    let pipeline = make_3step_pipeline();
    let executor = MockExecutor;

    let result = execute_pipeline(
        &pipeline,
        &ClaudeModel::Sonnet,
        Path::new("/tmp"),
        &executor,
    )
    .unwrap();

    assert!(matches!(result.status, PipelineStatus::AllSucceeded));
    assert_eq!(result.steps.len(), 3);

    for step_result in &result.steps {
        assert_eq!(step_result.status, JobStatus::Success);
    }

    // Step 1: raw command output
    assert!(result.steps[0]
        .output
        .as_ref()
        .unwrap()
        .stdout
        .contains("gather-data"));

    // Step 2: should receive step 1's output via stdin (piping)
    let s2_output = &result.steps[1].output.as_ref().unwrap().stdout;
    assert!(s2_output.contains("PIPED:"));

    // Step 3 (prompt): template variables should have been substituted
    let s3_output = &result.steps[2].output.as_ref().unwrap().stdout;
    assert!(s3_output.contains("AI response"));
}

#[test]
fn test_pipeline_output_chaining() {
    let pipeline = PipelineDefinition {
        id: "chain-test".to_string(),
        name: "Chain Test".to_string(),
        description: String::new(),
        steps: vec![
            PipelineStep {
                id: "s1".to_string(),
                name: "Producer".to_string(),
                task_type: StepTaskType::Command,
                task_ref: "first-output".to_string(),
                model: None,
                config: None,
                pass_output_to_next: true,
            },
            PipelineStep {
                id: "s2".to_string(),
                name: "Consumer".to_string(),
                task_type: StepTaskType::Command,
                task_ref: "second-output".to_string(),
                model: None,
                config: None,
                pass_output_to_next: false,
            },
        ],
        on_failure: FailureStrategy::Stop,
        output: OutputConfig::default(),
    };
    let executor = MockExecutor;

    let result = execute_pipeline(
        &pipeline,
        &ClaudeModel::Sonnet,
        Path::new("/tmp"),
        &executor,
    )
    .unwrap();

    assert!(matches!(result.status, PipelineStatus::AllSucceeded));

    // Step 2 should have received step 1's output via stdin
    let s2_out = &result.steps[1].output.as_ref().unwrap().stdout;
    assert!(s2_out.contains("PIPED:"));
    assert!(s2_out.contains("first-output"));
}

#[test]
fn test_pipeline_template_substitution() {
    // Test template substitution using the chain module directly
    let mut chain = cadence_pipeline::chain::OutputChain::new();
    chain.store("s1", "data from step 1");
    chain.store("s2", "data from step 2");

    let substituted = cadence_pipeline::template::substitute(
        "Summary: {s1.output} and {s2.output}",
        &chain,
    );

    assert!(substituted.contains("data from step 1"));
    assert!(substituted.contains("data from step 2"));
    assert!(!substituted.contains("{s1.output}"));
    assert!(!substituted.contains("{s2.output}"));
}

#[test]
fn test_pipeline_save_load_roundtrip() {
    let tmp = tempfile::TempDir::new().unwrap();
    let project_path = tmp.path().to_path_buf();
    cadence_project::init::init_project(&project_path, "pipeline-test").unwrap();

    let pipeline = make_3step_pipeline();
    cadence_config::save_pipeline(&project_path, &pipeline).unwrap();

    let loaded = cadence_config::load_pipeline(&project_path, "test-pipeline").unwrap();
    assert_eq!(loaded.id, "test-pipeline");
    assert_eq!(loaded.name, "Test Pipeline");
    assert_eq!(loaded.steps.len(), 3);
    assert_eq!(loaded.steps[0].id, "s1");
    assert_eq!(loaded.steps[1].model, Some(ClaudeModel::Haiku));
    assert_eq!(loaded.steps[2].model, Some(ClaudeModel::Opus));
    assert_eq!(loaded.on_failure, FailureStrategy::Stop);
}

#[test]
fn test_pipeline_stop_on_failure() {
    let mut pipeline = make_3step_pipeline();
    pipeline.on_failure = FailureStrategy::Stop;
    // Make step 2 fail by setting its ref to the fail trigger
    pipeline.steps[1].task_ref = "FAIL_STEP".to_string();

    let executor = FailingExecutor {
        fail_step: "FAIL_STEP".to_string(),
    };

    let result = execute_pipeline(
        &pipeline,
        &ClaudeModel::Sonnet,
        Path::new("/tmp"),
        &executor,
    )
    .unwrap();

    match &result.status {
        PipelineStatus::Failed { .. } => {} // Expected
        other => panic!("Expected Failed, got {:?}", other),
    }

    // Step 1 succeeds, step 2 fails, step 3 skipped
    assert_eq!(result.steps[0].status, JobStatus::Success);
    assert_eq!(result.steps[1].status, JobStatus::Failed);
    assert_eq!(result.steps[2].status, JobStatus::Skipped);
}

#[test]
fn test_pipeline_skip_on_failure() {
    let mut pipeline = make_3step_pipeline();
    pipeline.on_failure = FailureStrategy::Skip;
    pipeline.steps[1].task_ref = "FAIL_STEP".to_string();

    let executor = FailingExecutor {
        fail_step: "FAIL_STEP".to_string(),
    };

    let result = execute_pipeline(
        &pipeline,
        &ClaudeModel::Sonnet,
        Path::new("/tmp"),
        &executor,
    )
    .unwrap();

    // Pipeline should still complete (partial failure)
    // Step 1 succeeds, step 2 fails (skipped), step 3 still runs
    assert_eq!(result.steps[0].status, JobStatus::Success);
    assert_eq!(result.steps[1].status, JobStatus::Failed);
    // Step 3 should still execute
    assert_eq!(result.steps[2].status, JobStatus::Success);
}
