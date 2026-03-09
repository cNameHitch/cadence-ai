use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClaudeModel {
    Sonnet,
    Opus,
    Haiku,
}

impl ClaudeModel {
    pub fn cli_value(&self) -> &'static str {
        match self {
            ClaudeModel::Sonnet => "sonnet",
            ClaudeModel::Opus => "opus",
            ClaudeModel::Haiku => "haiku",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            ClaudeModel::Sonnet => "Sonnet",
            ClaudeModel::Opus => "Opus",
            ClaudeModel::Haiku => "Haiku",
        }
    }
}

impl Default for ClaudeModel {
    fn default() -> Self { ClaudeModel::Sonnet }
}

impl std::fmt::Display for ClaudeModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_is_sonnet() {
        assert_eq!(ClaudeModel::default(), ClaudeModel::Sonnet);
    }

    #[test]
    fn test_cli_value_correctness() {
        assert_eq!(ClaudeModel::Sonnet.cli_value(), "sonnet");
        assert_eq!(ClaudeModel::Opus.cli_value(), "opus");
        assert_eq!(ClaudeModel::Haiku.cli_value(), "haiku");
    }

    #[test]
    fn test_display_name() {
        assert_eq!(ClaudeModel::Sonnet.display_name(), "Sonnet");
        assert_eq!(ClaudeModel::Opus.display_name(), "Opus");
        assert_eq!(ClaudeModel::Haiku.display_name(), "Haiku");
    }

    #[test]
    fn test_display_trait() {
        assert_eq!(format!("{}", ClaudeModel::Sonnet), "Sonnet");
        assert_eq!(format!("{}", ClaudeModel::Opus), "Opus");
        assert_eq!(format!("{}", ClaudeModel::Haiku), "Haiku");
    }

    #[test]
    fn test_yaml_serialization_roundtrip() {
        for model in [ClaudeModel::Sonnet, ClaudeModel::Opus, ClaudeModel::Haiku] {
            let yaml = serde_yaml::to_string(&model).unwrap();
            let deserialized: ClaudeModel = serde_yaml::from_str(&yaml).unwrap();
            assert_eq!(model, deserialized);
        }
    }

    #[test]
    fn test_yaml_deserializes_lowercase() {
        let sonnet: ClaudeModel = serde_yaml::from_str("sonnet").unwrap();
        assert_eq!(sonnet, ClaudeModel::Sonnet);

        let opus: ClaudeModel = serde_yaml::from_str("opus").unwrap();
        assert_eq!(opus, ClaudeModel::Opus);

        let haiku: ClaudeModel = serde_yaml::from_str("haiku").unwrap();
        assert_eq!(haiku, ClaudeModel::Haiku);
    }

    #[test]
    fn test_json_serialization_roundtrip() {
        for model in [ClaudeModel::Sonnet, ClaudeModel::Opus, ClaudeModel::Haiku] {
            let json = serde_json::to_string(&model).unwrap();
            let deserialized: ClaudeModel = serde_json::from_str(&json).unwrap();
            assert_eq!(model, deserialized);
        }
    }

    #[test]
    fn test_yaml_rejects_invalid() {
        let result: Result<ClaudeModel, _> = serde_yaml::from_str("gpt4");
        assert!(result.is_err());
    }
}
