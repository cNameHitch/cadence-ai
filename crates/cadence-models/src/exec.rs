use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExecMode {
    Headless,
    Terminal,
}

impl Default for ExecMode {
    fn default() -> Self { ExecMode::Headless }
}

impl std::fmt::Display for ExecMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecMode::Headless => write!(f, "headless"),
            ExecMode::Terminal => write!(f, "terminal"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TerminalApp {
    #[serde(rename = "Terminal")]
    Terminal,
    #[serde(rename = "iTerm")]
    ITerm,
    #[serde(rename = "Warp")]
    Warp,
    #[serde(rename = "Ghostty")]
    Ghostty,
}

impl Default for TerminalApp {
    fn default() -> Self { TerminalApp::Terminal }
}

impl TerminalApp {
    pub fn app_name(&self) -> &'static str {
        match self {
            TerminalApp::Terminal => "Terminal",
            TerminalApp::ITerm => "iTerm",
            TerminalApp::Warp => "Warp",
            TerminalApp::Ghostty => "Ghostty",
        }
    }

    pub fn osascript_template(&self) -> &'static str {
        match self {
            TerminalApp::Terminal => r#"tell application "Terminal"
    activate
    do script "{COMMAND}"
end tell"#,
            TerminalApp::ITerm => r#"tell application "iTerm"
    create window with default profile
    tell current session of current window
        write text "{COMMAND}"
    end tell
end tell"#,
            TerminalApp::Warp => r#"tell application "Warp"
    activate
end tell
do shell script "echo '{COMMAND}' | pbcopy""#,
            TerminalApp::Ghostty => r#"tell application "Ghostty"
    activate
end tell
do shell script "echo '{COMMAND}' | pbcopy""#,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exec_mode_default() {
        assert_eq!(ExecMode::default(), ExecMode::Headless);
    }

    #[test]
    fn test_exec_mode_display() {
        assert_eq!(format!("{}", ExecMode::Headless), "headless");
        assert_eq!(format!("{}", ExecMode::Terminal), "terminal");
    }

    #[test]
    fn test_exec_mode_serde_roundtrip() {
        for mode in [ExecMode::Headless, ExecMode::Terminal] {
            let json = serde_json::to_string(&mode).unwrap();
            let deserialized: ExecMode = serde_json::from_str(&json).unwrap();
            assert_eq!(mode, deserialized);
        }
    }

    #[test]
    fn test_terminal_app_default() {
        assert_eq!(TerminalApp::default(), TerminalApp::Terminal);
    }

    #[test]
    fn test_terminal_app_names() {
        assert_eq!(TerminalApp::Terminal.app_name(), "Terminal");
        assert_eq!(TerminalApp::ITerm.app_name(), "iTerm");
        assert_eq!(TerminalApp::Warp.app_name(), "Warp");
        assert_eq!(TerminalApp::Ghostty.app_name(), "Ghostty");
    }

    #[test]
    fn test_terminal_app_osascript_templates() {
        // Terminal template uses "do script"
        let terminal_tmpl = TerminalApp::Terminal.osascript_template();
        assert!(terminal_tmpl.contains("tell application \"Terminal\""));
        assert!(terminal_tmpl.contains("do script \"{COMMAND}\""));
        assert!(terminal_tmpl.contains("activate"));

        // iTerm template uses "write text"
        let iterm_tmpl = TerminalApp::ITerm.osascript_template();
        assert!(iterm_tmpl.contains("tell application \"iTerm\""));
        assert!(iterm_tmpl.contains("write text \"{COMMAND}\""));
        assert!(iterm_tmpl.contains("create window with default profile"));

        // Warp template uses pbcopy
        let warp_tmpl = TerminalApp::Warp.osascript_template();
        assert!(warp_tmpl.contains("tell application \"Warp\""));
        assert!(warp_tmpl.contains("pbcopy"));

        // Ghostty template uses pbcopy
        let ghostty_tmpl = TerminalApp::Ghostty.osascript_template();
        assert!(ghostty_tmpl.contains("tell application \"Ghostty\""));
        assert!(ghostty_tmpl.contains("pbcopy"));
    }

    #[test]
    fn test_terminal_app_osascript_has_command_placeholder() {
        for app in [TerminalApp::Terminal, TerminalApp::ITerm, TerminalApp::Warp, TerminalApp::Ghostty] {
            let tmpl = app.osascript_template();
            assert!(tmpl.contains("{COMMAND}"), "Template for {:?} missing {{COMMAND}} placeholder", app);
        }
    }

    #[test]
    fn test_terminal_app_serde_casing() {
        // Terminal serializes as "Terminal"
        let json = serde_json::to_string(&TerminalApp::Terminal).unwrap();
        assert_eq!(json, "\"Terminal\"");

        // iTerm serializes as "iTerm"
        let json = serde_json::to_string(&TerminalApp::ITerm).unwrap();
        assert_eq!(json, "\"iTerm\"");

        // Warp serializes as "Warp"
        let json = serde_json::to_string(&TerminalApp::Warp).unwrap();
        assert_eq!(json, "\"Warp\"");

        // Ghostty serializes as "Ghostty"
        let json = serde_json::to_string(&TerminalApp::Ghostty).unwrap();
        assert_eq!(json, "\"Ghostty\"");
    }

    #[test]
    fn test_terminal_app_serde_roundtrip() {
        for app in [TerminalApp::Terminal, TerminalApp::ITerm, TerminalApp::Warp, TerminalApp::Ghostty] {
            let json = serde_json::to_string(&app).unwrap();
            let deserialized: TerminalApp = serde_json::from_str(&json).unwrap();
            assert_eq!(app, deserialized);
        }
    }
}
