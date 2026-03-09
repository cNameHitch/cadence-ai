use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskType {
    Skill,
    Prompt,
    Command,
    Pipeline,
}

impl std::fmt::Display for TaskType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskType::Skill => write!(f, "skill"),
            TaskType::Prompt => write!(f, "prompt"),
            TaskType::Command => write!(f, "command"),
            TaskType::Pipeline => write!(f, "pipeline"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum TaskRef {
    Skill {
        #[serde(rename = "ref")]
        skill_ref: String,
        #[serde(default)]
        config: Option<serde_yaml::Value>,
    },
    Prompt {
        #[serde(rename = "ref")]
        prompt_ref: String,
    },
    Command {
        #[serde(rename = "ref")]
        command_ref: String,
        #[serde(default)]
        working_dir: Option<String>,
        #[serde(default = "default_shell")]
        shell: String,
    },
    Pipeline {
        #[serde(rename = "ref")]
        pipeline_ref: String,
    },
}

fn default_shell() -> String { "/bin/bash".to_string() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_type_display() {
        assert_eq!(format!("{}", TaskType::Skill), "skill");
        assert_eq!(format!("{}", TaskType::Prompt), "prompt");
        assert_eq!(format!("{}", TaskType::Command), "command");
        assert_eq!(format!("{}", TaskType::Pipeline), "pipeline");
    }

    #[test]
    fn test_task_type_serde_roundtrip() {
        for tt in [TaskType::Skill, TaskType::Prompt, TaskType::Command, TaskType::Pipeline] {
            let json = serde_json::to_string(&tt).unwrap();
            let deserialized: TaskType = serde_json::from_str(&json).unwrap();
            assert_eq!(tt, deserialized);
        }
    }

    #[test]
    fn test_task_ref_deserialize_skill() {
        let json = r#"{"type": "skill", "ref": "code-review", "config": {"depth": "deep"}}"#;
        let task: TaskRef = serde_json::from_str(json).unwrap();
        match task {
            TaskRef::Skill { skill_ref, config } => {
                assert_eq!(skill_ref, "code-review");
                assert!(config.is_some());
            }
            _ => panic!("Expected Skill variant"),
        }
    }

    #[test]
    fn test_task_ref_deserialize_skill_without_config() {
        let json = r#"{"type": "skill", "ref": "code-review"}"#;
        let task: TaskRef = serde_json::from_str(json).unwrap();
        match task {
            TaskRef::Skill { skill_ref, config } => {
                assert_eq!(skill_ref, "code-review");
                assert!(config.is_none());
            }
            _ => panic!("Expected Skill variant"),
        }
    }

    #[test]
    fn test_task_ref_deserialize_prompt() {
        let json = r#"{"type": "prompt", "ref": "daily-summary"}"#;
        let task: TaskRef = serde_json::from_str(json).unwrap();
        match task {
            TaskRef::Prompt { prompt_ref } => {
                assert_eq!(prompt_ref, "daily-summary");
            }
            _ => panic!("Expected Prompt variant"),
        }
    }

    #[test]
    fn test_task_ref_deserialize_command() {
        let json = r#"{"type": "command", "ref": "echo hello", "working_dir": "/tmp"}"#;
        let task: TaskRef = serde_json::from_str(json).unwrap();
        match task {
            TaskRef::Command { command_ref, working_dir, shell } => {
                assert_eq!(command_ref, "echo hello");
                assert_eq!(working_dir, Some("/tmp".to_string()));
                assert_eq!(shell, "/bin/bash");
            }
            _ => panic!("Expected Command variant"),
        }
    }

    #[test]
    fn test_task_ref_deserialize_command_defaults() {
        let json = r#"{"type": "command", "ref": "ls -la"}"#;
        let task: TaskRef = serde_json::from_str(json).unwrap();
        match task {
            TaskRef::Command { command_ref, working_dir, shell } => {
                assert_eq!(command_ref, "ls -la");
                assert!(working_dir.is_none());
                assert_eq!(shell, "/bin/bash");
            }
            _ => panic!("Expected Command variant"),
        }
    }

    #[test]
    fn test_task_ref_deserialize_command_custom_shell() {
        let json = r#"{"type": "command", "ref": "ls", "shell": "/bin/zsh"}"#;
        let task: TaskRef = serde_json::from_str(json).unwrap();
        match task {
            TaskRef::Command { shell, .. } => {
                assert_eq!(shell, "/bin/zsh");
            }
            _ => panic!("Expected Command variant"),
        }
    }

    #[test]
    fn test_task_ref_deserialize_pipeline() {
        let json = r#"{"type": "pipeline", "ref": "deploy-pipeline"}"#;
        let task: TaskRef = serde_json::from_str(json).unwrap();
        match task {
            TaskRef::Pipeline { pipeline_ref } => {
                assert_eq!(pipeline_ref, "deploy-pipeline");
            }
            _ => panic!("Expected Pipeline variant"),
        }
    }

    #[test]
    fn test_task_ref_rejects_unknown_type() {
        let json = r#"{"type": "unknown", "ref": "something"}"#;
        let result: Result<TaskRef, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_task_ref_serialization_roundtrip() {
        let skill = TaskRef::Skill {
            skill_ref: "test-skill".to_string(),
            config: None,
        };
        let json = serde_json::to_string(&skill).unwrap();
        let deserialized: TaskRef = serde_json::from_str(&json).unwrap();
        match deserialized {
            TaskRef::Skill { skill_ref, config } => {
                assert_eq!(skill_ref, "test-skill");
                assert!(config.is_none());
            }
            _ => panic!("Expected Skill variant"),
        }
    }
}
