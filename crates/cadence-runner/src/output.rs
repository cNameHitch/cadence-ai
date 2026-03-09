use std::path::Path;
use cadence_models::OutputConfig;
use cadence_pipeline::TaskOutput;
use crate::RunnerError;
use chrono::Utc;

pub fn write_result(
    project_path: &Path,
    job_id: &str,
    output: &TaskOutput,
    config: &OutputConfig,
) -> Result<String, RunnerError> {
    let results_dir = project_path.join(".cadence").join("results").join(job_id);
    std::fs::create_dir_all(&results_dir)?;

    let timestamp = Utc::now().format("%Y-%m-%dT%H-%M-%SZ");
    let extension = match config.result_format {
        cadence_models::ResultFormat::Markdown => "md",
        cadence_models::ResultFormat::Json => "json",
        cadence_models::ResultFormat::Raw => "txt",
    };
    let filename = format!("{}.{}", timestamp, extension);
    let path = results_dir.join(&filename);

    std::fs::write(&path, &output.stdout)?;
    Ok(path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::time::Duration;

    #[test]
    fn test_write_result_creates_file() {
        let tmp = TempDir::new().unwrap();
        let project_path = tmp.path();

        let output = TaskOutput {
            stdout: "Hello, result!".to_string(),
            stderr: String::new(),
            exit_code: 0,
            duration: Duration::from_millis(100),
        };

        let config = OutputConfig {
            save_result: true,
            result_format: cadence_models::ResultFormat::Markdown,
        };

        let result_path = write_result(project_path, "test-job", &output, &config).unwrap();
        assert!(result_path.ends_with(".md"));

        let content = std::fs::read_to_string(&result_path).unwrap();
        assert_eq!(content, "Hello, result!");
    }

    #[test]
    fn test_write_result_json_format() {
        let tmp = TempDir::new().unwrap();
        let project_path = tmp.path();

        let output = TaskOutput {
            stdout: "{\"key\": \"value\"}".to_string(),
            stderr: String::new(),
            exit_code: 0,
            duration: Duration::from_millis(50),
        };

        let config = OutputConfig {
            save_result: true,
            result_format: cadence_models::ResultFormat::Json,
        };

        let result_path = write_result(project_path, "json-job", &output, &config).unwrap();
        assert!(result_path.ends_with(".json"));

        let content = std::fs::read_to_string(&result_path).unwrap();
        assert_eq!(content, "{\"key\": \"value\"}");
    }

    #[test]
    fn test_write_result_raw_format() {
        let tmp = TempDir::new().unwrap();
        let project_path = tmp.path();

        let output = TaskOutput {
            stdout: "raw output data".to_string(),
            stderr: String::new(),
            exit_code: 0,
            duration: Duration::from_millis(10),
        };

        let config = OutputConfig {
            save_result: true,
            result_format: cadence_models::ResultFormat::Raw,
        };

        let result_path = write_result(project_path, "raw-job", &output, &config).unwrap();
        assert!(result_path.ends_with(".txt"));

        let content = std::fs::read_to_string(&result_path).unwrap();
        assert_eq!(content, "raw output data");
    }

    #[test]
    fn test_write_result_creates_directory_structure() {
        let tmp = TempDir::new().unwrap();
        let project_path = tmp.path();

        let output = TaskOutput {
            stdout: "data".to_string(),
            stderr: String::new(),
            exit_code: 0,
            duration: Duration::from_millis(10),
        };

        let config = OutputConfig::default();
        let _ = write_result(project_path, "dir-test", &output, &config).unwrap();

        let results_dir = project_path.join(".cadence").join("results").join("dir-test");
        assert!(results_dir.is_dir());
    }
}
