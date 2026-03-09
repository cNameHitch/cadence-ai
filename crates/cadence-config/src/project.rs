use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use cadence_models::{ClaudeModel, ExecMode};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub default_model: Option<ClaudeModel>,
    #[serde(default)]
    pub default_mode: Option<ExecMode>,
    #[serde(default)]
    pub env: HashMap<String, String>,
}
