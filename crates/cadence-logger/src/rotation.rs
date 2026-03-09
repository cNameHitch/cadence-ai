use std::path::Path;
use chrono::{Utc, Duration};
use crate::LogError;

pub fn enforce_retention(log_dir: &Path, retention_days: u32) -> Result<u64, LogError> {
    if !log_dir.exists() {
        return Ok(0);
    }

    let cutoff = Utc::now() - Duration::days(retention_days as i64);
    let mut bytes_freed: u64 = 0;

    let entries = std::fs::read_dir(log_dir)?;
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            bytes_freed += enforce_retention_dir(&path, &cutoff)?;
        }
    }

    Ok(bytes_freed)
}

fn enforce_retention_dir(dir: &Path, cutoff: &chrono::DateTime<Utc>) -> Result<u64, LogError> {
    let mut bytes_freed: u64 = 0;
    let entries = std::fs::read_dir(dir)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        // Skip last_result.yaml (always keep)
        if path.file_name().map(|n| n == "last_result.yaml").unwrap_or(false) {
            continue;
        }

        if let Ok(metadata) = path.metadata() {
            if let Ok(modified) = metadata.modified() {
                let modified_dt: chrono::DateTime<Utc> = modified.into();
                if modified_dt < *cutoff {
                    let size = metadata.len();
                    if std::fs::remove_file(&path).is_ok() {
                        bytes_freed += size;
                    }
                }
            }
        }
    }

    Ok(bytes_freed)
}
