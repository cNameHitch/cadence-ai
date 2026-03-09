use cadence_models::{JobDefinition, PipelineDefinition};

#[derive(Debug, Clone)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
    pub severity: Severity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

pub fn validate_job(job: &JobDefinition) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    if job.id.is_empty() {
        errors.push(ValidationError {
            field: "id".to_string(),
            message: "Job ID cannot be empty".to_string(),
            severity: Severity::Error,
        });
    }

    if job.name.is_empty() {
        errors.push(ValidationError {
            field: "name".to_string(),
            message: "Job name cannot be empty".to_string(),
            severity: Severity::Error,
        });
    }

    if job.cron.is_empty() {
        errors.push(ValidationError {
            field: "cron".to_string(),
            message: "Cron expression cannot be empty".to_string(),
            severity: Severity::Error,
        });
    } else if validate_cron(&job.cron).is_err() {
        errors.push(ValidationError {
            field: "cron".to_string(),
            message: format!("Invalid cron expression: {}", job.cron),
            severity: Severity::Error,
        });
    }

    if job.timeout_seconds == 0 {
        errors.push(ValidationError {
            field: "timeout_seconds".to_string(),
            message: "Timeout must be greater than 0".to_string(),
            severity: Severity::Warning,
        });
    }

    errors
}

pub fn validate_pipeline(pipeline: &PipelineDefinition) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    if pipeline.id.is_empty() {
        errors.push(ValidationError {
            field: "id".to_string(),
            message: "Pipeline ID cannot be empty".to_string(),
            severity: Severity::Error,
        });
    }

    if pipeline.name.is_empty() {
        errors.push(ValidationError {
            field: "name".to_string(),
            message: "Pipeline name cannot be empty".to_string(),
            severity: Severity::Error,
        });
    }

    if pipeline.steps.is_empty() {
        errors.push(ValidationError {
            field: "steps".to_string(),
            message: "Pipeline must have at least one step".to_string(),
            severity: Severity::Warning,
        });
    }

    // Check for duplicate step IDs
    let mut seen_ids = std::collections::HashSet::new();
    for step in &pipeline.steps {
        if !seen_ids.insert(&step.id) {
            errors.push(ValidationError {
                field: format!("steps[{}].id", step.id),
                message: format!("Duplicate step ID: {}", step.id),
                severity: Severity::Error,
            });
        }
    }

    errors
}

pub fn validate_cron(cron: &str) -> Result<(), ValidationError> {
    if cron.is_empty() {
        return Err(ValidationError {
            field: "cron".to_string(),
            message: "Cron expression cannot be empty".to_string(),
            severity: Severity::Error,
        });
    }

    let parts: Vec<&str> = cron.split_whitespace().collect();
    if parts.len() != 5 {
        return Err(ValidationError {
            field: "cron".to_string(),
            message: format!("Expected 5 fields, got {}", parts.len()),
            severity: Severity::Error,
        });
    }

    let ranges: [(&str, u32, u32); 5] = [
        ("minute", 0, 59),
        ("hour", 0, 23),
        ("day_of_month", 1, 31),
        ("month", 1, 12),
        ("day_of_week", 0, 7),
    ];

    for (i, part) in parts.iter().enumerate() {
        let (field, min, max) = ranges[i];
        if *part == "*" { continue; }

        if part.starts_with("*/") {
            let step: u32 = part[2..].parse().map_err(|_| ValidationError {
                field: field.to_string(),
                message: format!("Invalid step value: {}", part),
                severity: Severity::Error,
            })?;
            if step == 0 || step > max {
                return Err(ValidationError {
                    field: field.to_string(),
                    message: format!("Step value {} out of range for {}", step, field),
                    severity: Severity::Error,
                });
            }
            continue;
        }

        // Handle comma-separated lists
        for subpart in part.split(',') {
            if subpart.contains('-') {
                let bounds: Vec<&str> = subpart.split('-').collect();
                if bounds.len() != 2 {
                    return Err(ValidationError {
                        field: field.to_string(),
                        message: format!("Invalid range: {}", subpart),
                        severity: Severity::Error,
                    });
                }
                let start: u32 = bounds[0].parse().map_err(|_| ValidationError {
                    field: field.to_string(),
                    message: format!("Invalid range start: {}", bounds[0]),
                    severity: Severity::Error,
                })?;
                let end: u32 = bounds[1].parse().map_err(|_| ValidationError {
                    field: field.to_string(),
                    message: format!("Invalid range end: {}", bounds[1]),
                    severity: Severity::Error,
                })?;
                if start < min || end > max || start > end {
                    return Err(ValidationError {
                        field: field.to_string(),
                        message: format!("Range {}-{} out of bounds for {} ({}-{})", start, end, field, min, max),
                        severity: Severity::Error,
                    });
                }
            } else {
                let val: u32 = subpart.parse().map_err(|_| ValidationError {
                    field: field.to_string(),
                    message: format!("Invalid value: {}", subpart),
                    severity: Severity::Error,
                })?;
                if val < min || val > max {
                    return Err(ValidationError {
                        field: field.to_string(),
                        message: format!("Value {} out of range for {} ({}-{})", val, field, min, max),
                        severity: Severity::Error,
                    });
                }
            }
        }
    }

    Ok(())
}
