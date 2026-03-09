pub mod parser;
pub mod matcher;
pub mod next;
pub mod human;

pub use parser::parse;
pub use matcher::matches;
pub use next::{next_run, next_runs};
pub use human::{describe, short_label};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CronError {
    #[error("Expected 5 fields, got {count}: \"{expr}\"")]
    WrongFieldCount { expr: String, count: usize },

    #[error("Invalid value in {field} field: {value} (expected {min}-{max})")]
    OutOfRange { field: &'static str, value: u32, min: u32, max: u32 },

    #[error("Failed to parse {field} field: \"{raw}\"")]
    ParseField { field: &'static str, raw: String },

    #[error("Empty cron expression")]
    Empty,
}
