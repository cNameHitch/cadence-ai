use std::time::Duration;
use std::future::Future;
use cadence_pipeline::TaskOutput;
use crate::RunnerError;

pub async fn with_retry<F, Fut>(
    retry_count: u32,
    retry_delay: Duration,
    job_id: &str,
    f: F,
) -> Result<TaskOutput, RunnerError>
where
    F: Fn() -> Fut,
    Fut: Future<Output = Result<TaskOutput, RunnerError>>,
{
    let mut last_error = None;

    for attempt in 0..=retry_count {
        if attempt > 0 {
            tracing::info!("Retrying job '{}' (attempt {}/{})", job_id, attempt, retry_count);
            tokio::time::sleep(retry_delay).await;
        }

        match f().await {
            Ok(output) => return Ok(output),
            Err(e) => {
                tracing::warn!("Job '{}' attempt {} failed: {}", job_id, attempt + 1, e);
                last_error = Some(e);
            }
        }
    }

    Err(last_error.unwrap_or(RunnerError::CommandExecFailed {
        message: "All retry attempts exhausted".to_string(),
        stderr: String::new(),
        exit_code: -1,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;

    #[tokio::test]
    async fn test_retry_succeeds_on_first_attempt() {
        let call_count = Arc::new(AtomicU32::new(0));
        let cc = call_count.clone();

        let result = with_retry(
            3,
            Duration::from_millis(1),
            "test-job",
            || {
                let cc = cc.clone();
                async move {
                    cc.fetch_add(1, Ordering::SeqCst);
                    Ok(TaskOutput {
                        stdout: "success".to_string(),
                        stderr: String::new(),
                        exit_code: 0,
                        duration: Duration::from_millis(10),
                    })
                }
            },
        ).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().stdout, "success");
        assert_eq!(call_count.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn test_retry_succeeds_on_nth_attempt() {
        let call_count = Arc::new(AtomicU32::new(0));
        let cc = call_count.clone();

        let result = with_retry(
            3,
            Duration::from_millis(1),
            "flaky-job",
            || {
                let cc = cc.clone();
                async move {
                    let count = cc.fetch_add(1, Ordering::SeqCst);
                    if count < 2 {
                        Err(RunnerError::CommandExecFailed {
                            message: format!("Attempt {} failed", count + 1),
                            stderr: String::new(),
                            exit_code: 1,
                        })
                    } else {
                        Ok(TaskOutput {
                            stdout: "recovered".to_string(),
                            stderr: String::new(),
                            exit_code: 0,
                            duration: Duration::from_millis(10),
                        })
                    }
                }
            },
        ).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().stdout, "recovered");
        assert_eq!(call_count.load(Ordering::SeqCst), 3); // 2 failures + 1 success
    }

    #[tokio::test]
    async fn test_retry_exhaustion() {
        let call_count = Arc::new(AtomicU32::new(0));
        let cc = call_count.clone();

        let result = with_retry(
            2,
            Duration::from_millis(1),
            "always-fail",
            || {
                let cc = cc.clone();
                async move {
                    cc.fetch_add(1, Ordering::SeqCst);
                    Err(RunnerError::CommandExecFailed {
                        message: "always fails".to_string(),
                        stderr: "error details".to_string(),
                        exit_code: 1,
                    })
                }
            },
        ).await;

        assert!(result.is_err());
        // 1 initial attempt + 2 retries = 3 total calls
        assert_eq!(call_count.load(Ordering::SeqCst), 3);

        let err = result.unwrap_err();
        let err_msg = err.to_string();
        assert!(err_msg.contains("always fails"), "Error should contain the last failure message: {}", err_msg);
    }

    #[tokio::test]
    async fn test_retry_zero_retries_runs_once() {
        let call_count = Arc::new(AtomicU32::new(0));
        let cc = call_count.clone();

        let result = with_retry(
            0,
            Duration::from_millis(1),
            "no-retry",
            || {
                let cc = cc.clone();
                async move {
                    cc.fetch_add(1, Ordering::SeqCst);
                    Err(RunnerError::CommandExecFailed {
                        message: "fail".to_string(),
                        stderr: String::new(),
                        exit_code: 1,
                    })
                }
            },
        ).await;

        assert!(result.is_err());
        assert_eq!(call_count.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn test_retry_preserves_timeout_error() {
        let result = with_retry(
            1,
            Duration::from_millis(1),
            "timeout-job",
            || async {
                Err(RunnerError::Timeout { seconds: 60 })
            },
        ).await;

        assert!(result.is_err());
        match result.unwrap_err() {
            RunnerError::Timeout { seconds } => assert_eq!(seconds, 60),
            other => panic!("Expected Timeout error, got: {:?}", other),
        }
    }
}
