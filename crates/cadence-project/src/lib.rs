pub mod registry;
pub mod discover;
pub mod init;
pub mod library;
pub mod resolve;

use cadence_models::TaskType;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProjectError {
    #[error("Project not found: {id}")]
    NotFound { id: String },
    #[error("Project already registered: {path}")]
    AlreadyRegistered { path: String },
    #[error("Invalid project path: {path}")]
    InvalidPath { path: String },
    #[error("Config error: {0}")]
    Config(#[from] cadence_config::ConfigError),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Skill not found: {skill_ref} (searched project and global)")]
    SkillNotFound { skill_ref: String },
    #[error("Prompt file not found: {path}")]
    PromptNotFound { path: String },
}

#[derive(Debug, Clone)]
pub struct LibraryItem {
    pub id: String,
    pub name: String,
    pub item_type: TaskType,
    pub scope: LibraryScope,
    pub path: PathBuf,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryScope {
    Project,
    Global,
}
