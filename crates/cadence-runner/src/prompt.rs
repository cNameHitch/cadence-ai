use std::path::Path;
use cadence_config::ResolvedJobConfig;
use cadence_pipeline::TaskOutput;
use crate::RunnerError;

pub async fn execute_prompt(
    prompt_ref: &str,
    resolved: &ResolvedJobConfig,
    project_path: &Path,
    stdin_input: Option<&str>,
) -> Result<TaskOutput, RunnerError> {
    // Resolve prompt content
    let prompt_text = cadence_project::resolve::resolve_prompt(project_path, prompt_ref)
        .map_err(|_| RunnerError::PromptFileNotFound { path: prompt_ref.to_string() })?;

    let mut invocation = crate::claude::ClaudeInvocation::new(resolved);
    invocation.args.push("-p".to_string());
    invocation.args.push(prompt_text);
    invocation.args.push("--model".to_string());
    invocation.args.push(resolved.model.cli_value().to_string());
    invocation.args.push("--output-format".to_string());
    invocation.args.push("json".to_string());
    invocation.args.push("--dangerously-skip-permissions".to_string());

    if let Some(input) = stdin_input {
        invocation.stdin = Some(input.to_string());
    }

    invocation.working_dir = project_path.to_path_buf();
    invocation.timeout = std::time::Duration::from_secs(resolved.timeout_seconds);

    invocation.run().await
}
