use std::path::Path;
use cadence_config::ResolvedJobConfig;
use cadence_pipeline::TaskOutput;
use crate::RunnerError;

pub async fn execute_skill(
    skill_ref: &str,
    config: Option<&serde_yaml::Value>,
    resolved: &ResolvedJobConfig,
    project_path: &Path,
) -> Result<TaskOutput, RunnerError> {
    // Resolve skill directory
    let skill_path = cadence_project::resolve::resolve_skill(project_path, skill_ref)
        .map_err(|_| RunnerError::SkillNotFound { skill_ref: skill_ref.to_string() })?;

    // Verify PROMPT.md exists
    if !skill_path.join("PROMPT.md").is_file() {
        return Err(RunnerError::SkillNotFound { skill_ref: skill_ref.to_string() });
    }

    let mut invocation = crate::claude::ClaudeInvocation::new(resolved);
    invocation.args.push("--skill".to_string());
    invocation.args.push(skill_path.display().to_string());
    invocation.args.push("--model".to_string());
    invocation.args.push(resolved.model.cli_value().to_string());
    invocation.args.push("--print".to_string());
    invocation.args.push("--dangerously-skip-permissions".to_string());

    // If config provided, write temp JSON file
    if let Some(cfg) = config {
        let temp_path = std::env::temp_dir().join(format!("cadence-skill-config-{}.json", skill_ref));
        let json = serde_json::to_string(cfg)
            .map_err(|e| RunnerError::OutputWrite(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        std::fs::write(&temp_path, &json)?;
        invocation.args.push("--config".to_string());
        invocation.args.push(temp_path.display().to_string());
    }

    invocation.working_dir = project_path.to_path_buf();
    invocation.timeout = std::time::Duration::from_secs(resolved.timeout_seconds);

    invocation.run().await
}
