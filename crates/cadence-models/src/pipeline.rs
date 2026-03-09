use serde::{Serialize, Deserialize};
use crate::model::ClaudeModel;
use crate::job::OutputConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineDefinition {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub steps: Vec<PipelineStep>,
    #[serde(default)]
    pub on_failure: FailureStrategy,
    #[serde(default)]
    pub output: OutputConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStep {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub task_type: StepTaskType,
    #[serde(rename = "ref")]
    pub task_ref: String,
    #[serde(default)]
    pub model: Option<ClaudeModel>,
    #[serde(default)]
    pub config: Option<serde_yaml::Value>,
    #[serde(default)]
    pub pass_output_to_next: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepTaskType {
    Skill,
    Prompt,
    Command,
}

impl std::fmt::Display for StepTaskType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StepTaskType::Skill => write!(f, "skill"),
            StepTaskType::Prompt => write!(f, "prompt"),
            StepTaskType::Command => write!(f, "command"),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FailureStrategy {
    #[default]
    Stop,
    Skip,
    Retry,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job::ResultFormat;

    #[test]
    fn test_failure_strategy_default() {
        assert_eq!(FailureStrategy::default(), FailureStrategy::Stop);
    }

    #[test]
    fn test_failure_strategy_serde() {
        for strategy in [FailureStrategy::Stop, FailureStrategy::Skip, FailureStrategy::Retry] {
            let json = serde_json::to_string(&strategy).unwrap();
            let deserialized: FailureStrategy = serde_json::from_str(&json).unwrap();
            assert_eq!(strategy, deserialized);
        }
    }

    #[test]
    fn test_step_task_type_display() {
        assert_eq!(format!("{}", StepTaskType::Skill), "skill");
        assert_eq!(format!("{}", StepTaskType::Prompt), "prompt");
        assert_eq!(format!("{}", StepTaskType::Command), "command");
    }

    #[test]
    fn test_step_task_type_cannot_be_pipeline() {
        let json = "\"pipeline\"";
        let result: Result<StepTaskType, _> = serde_json::from_str(json);
        assert!(result.is_err(), "StepTaskType should not accept 'pipeline' as a valid variant");
    }

    #[test]
    fn test_step_task_type_only_valid_values() {
        // Verify only skill, prompt, command are valid
        for valid in ["\"skill\"", "\"prompt\"", "\"command\""] {
            let result: Result<StepTaskType, _> = serde_json::from_str(valid);
            assert!(result.is_ok(), "StepTaskType should accept {}", valid);
        }

        for invalid in ["\"pipeline\"", "\"unknown\"", "\"Pipeline\""] {
            let result: Result<StepTaskType, _> = serde_json::from_str(invalid);
            assert!(result.is_err(), "StepTaskType should reject {}", invalid);
        }
    }

    #[test]
    fn test_pipeline_step_defaults() {
        let json = r#"{
            "id": "step-1",
            "name": "First Step",
            "type": "command",
            "ref": "echo hello"
        }"#;
        let step: PipelineStep = serde_json::from_str(json).unwrap();
        assert_eq!(step.id, "step-1");
        assert_eq!(step.name, "First Step");
        assert_eq!(step.task_type, StepTaskType::Command);
        assert_eq!(step.task_ref, "echo hello");
        assert!(step.model.is_none());
        assert!(step.config.is_none());
        assert!(!step.pass_output_to_next);
    }

    #[test]
    fn test_pipeline_step_with_model_and_config() {
        let json = r#"{
            "id": "step-2",
            "name": "AI Step",
            "type": "skill",
            "ref": "code-review",
            "model": "opus",
            "config": {"depth": "deep"},
            "pass_output_to_next": true
        }"#;
        let step: PipelineStep = serde_json::from_str(json).unwrap();
        assert_eq!(step.task_type, StepTaskType::Skill);
        assert_eq!(step.model, Some(crate::model::ClaudeModel::Opus));
        assert!(step.config.is_some());
        assert!(step.pass_output_to_next);
    }

    #[test]
    fn test_pipeline_definition_defaults() {
        let json = r#"{
            "id": "pipe-1",
            "name": "Test Pipeline",
            "steps": [
                {"id": "s1", "name": "Step 1", "type": "command", "ref": "echo 1"}
            ]
        }"#;
        let pipeline: PipelineDefinition = serde_json::from_str(json).unwrap();
        assert_eq!(pipeline.id, "pipe-1");
        assert_eq!(pipeline.name, "Test Pipeline");
        assert_eq!(pipeline.description, "");
        assert_eq!(pipeline.steps.len(), 1);
        assert_eq!(pipeline.on_failure, FailureStrategy::Stop);
        assert!(pipeline.output.save_result);
        assert_eq!(pipeline.output.result_format, ResultFormat::Markdown);
    }

    #[test]
    fn test_pipeline_definition_full() {
        let json = r#"{
            "id": "pipe-2",
            "name": "Full Pipeline",
            "description": "A complete pipeline",
            "steps": [
                {"id": "s1", "name": "Build", "type": "command", "ref": "cargo build", "pass_output_to_next": true},
                {"id": "s2", "name": "Review", "type": "skill", "ref": "code-review", "model": "sonnet"}
            ],
            "on_failure": "skip",
            "output": {"save_result": true, "result_format": "json"}
        }"#;
        let pipeline: PipelineDefinition = serde_json::from_str(json).unwrap();
        assert_eq!(pipeline.steps.len(), 2);
        assert_eq!(pipeline.on_failure, FailureStrategy::Skip);
        assert!(pipeline.steps[0].pass_output_to_next);
        assert_eq!(pipeline.output.result_format, ResultFormat::Json);
    }

    #[test]
    fn test_pipeline_step_rejects_pipeline_type() {
        let json = r#"{
            "id": "pipe-bad",
            "name": "Bad Pipeline",
            "steps": [
                {"id": "s1", "name": "Nested", "type": "pipeline", "ref": "other-pipe"}
            ]
        }"#;
        let result: Result<PipelineDefinition, _> = serde_json::from_str(json);
        assert!(result.is_err(), "Pipeline steps should not accept type 'pipeline'");
    }
}
