use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRef {
    pub id: String,
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NotificationMethod {
    #[default]
    Native,
    #[serde(rename = "terminal-notifier")]
    TerminalNotifier,
    None,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notification_method_default() {
        assert_eq!(NotificationMethod::default(), NotificationMethod::Native);
    }

    #[test]
    fn test_notification_method_serde() {
        let json = serde_json::to_string(&NotificationMethod::Native).unwrap();
        assert_eq!(json, "\"native\"");

        let json = serde_json::to_string(&NotificationMethod::TerminalNotifier).unwrap();
        assert_eq!(json, "\"terminal-notifier\"");

        let json = serde_json::to_string(&NotificationMethod::None).unwrap();
        assert_eq!(json, "\"none\"");
    }

    #[test]
    fn test_notification_method_roundtrip() {
        for method in [NotificationMethod::Native, NotificationMethod::TerminalNotifier, NotificationMethod::None] {
            let json = serde_json::to_string(&method).unwrap();
            let deserialized: NotificationMethod = serde_json::from_str(&json).unwrap();
            assert_eq!(method, deserialized);
        }
    }

    #[test]
    fn test_project_ref_serde_roundtrip() {
        let project = ProjectRef {
            id: "proj-1".to_string(),
            name: "My Project".to_string(),
            path: "/Users/dev/my-project".to_string(),
        };
        let json = serde_json::to_string(&project).unwrap();
        let deserialized: ProjectRef = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, "proj-1");
        assert_eq!(deserialized.name, "My Project");
        assert_eq!(deserialized.path, "/Users/dev/my-project");
    }
}
