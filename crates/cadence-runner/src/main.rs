use clap::Parser;
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(name = "cadence-runner", about = "Cadence AI job runner")]
struct Args {
    /// Absolute path to project directory
    #[arg(long)]
    project: PathBuf,

    /// Job ID (matches {job_id}.job.yaml)
    #[arg(long)]
    job: String,

    /// Terminal mode: don't redirect stdout/stderr to files
    #[arg(long)]
    interactive: bool,

    /// Print what would execute without running
    #[arg(long)]
    dry_run: bool,

    /// Increase log verbosity
    #[arg(long)]
    verbose: bool,
}

type JobOutput = Result<cadence_models::JobResult, cadence_runner::RunnerError>;

#[tokio::main]
async fn main() {
    let args = Args::parse();

    // Initialize logging
    let log_dir = args.project.join(".cadence").join("logs");
    if let Err(e) = cadence_logger::init_runner_logging(&log_dir, &args.job, args.verbose) {
        eprintln!("Failed to initialize logging: {}", e);
    }

    // Spawn the job execution in a tokio task so we can race it against signals
    let project = args.project.clone();
    let job = args.job.clone();
    let interactive = args.interactive;
    let dry_run = args.dry_run;
    let verbose = args.verbose;

    let job_handle = tokio::spawn(async move {
        cadence_runner::execute::execute_job(&project, &job, interactive, dry_run, verbose).await
    });

    // Pin the handle so we can poll it by &mut reference in select!
    tokio::pin!(job_handle);

    // Set up signal handlers
    let ctrl_c = tokio::signal::ctrl_c();

    #[cfg(unix)]
    let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("failed to install SIGTERM handler");

    // Race job execution against signal handlers
    let signal_name: Option<&str>;

    #[cfg(unix)]
    {
        signal_name = tokio::select! {
            result = &mut job_handle => {
                process::exit(handle_job_result(result));
            }
            _ = ctrl_c => {
                Some("SIGINT")
            }
            _ = sigterm.recv() => {
                Some("SIGTERM")
            }
        };
    }

    #[cfg(not(unix))]
    {
        signal_name = tokio::select! {
            result = &mut job_handle => {
                process::exit(handle_job_result(result));
            }
            _ = ctrl_c => {
                Some("SIGINT")
            }
        };
    }

    // If we reach here, a signal was received
    let signal_name = signal_name.unwrap();
    tracing::warn!(
        "Received {}, waiting up to 5 seconds for current operation to complete",
        signal_name
    );

    // Give the running task up to 5 seconds to finish gracefully
    match tokio::time::timeout(std::time::Duration::from_secs(5), &mut job_handle).await {
        Ok(result) => {
            // Job finished within the grace period -- use its natural exit code
            let code = handle_job_result(result);
            if code == 0 {
                tracing::info!(
                    "Job completed successfully during {} grace period",
                    signal_name
                );
            } else {
                tracing::error!("Job failed during {} grace period", signal_name);
            }
            process::exit(code);
        }
        Err(_) => {
            tracing::warn!(
                "Job did not complete within 5-second grace period after {}",
                signal_name
            );
            tracing::warn!("Exiting with status timed_out (code 124)");
            process::exit(124);
        }
    }
}

/// Handle the completed job result and return the appropriate exit code.
fn handle_job_result(result: Result<JobOutput, tokio::task::JoinError>) -> i32 {
    match result {
        Ok(Ok(job_result)) => {
            if job_result.status == cadence_models::JobStatus::Success {
                tracing::info!("Job completed successfully");
                0
            } else {
                tracing::error!("Job failed: {:?}", job_result.error_message);
                1
            }
        }
        Ok(Err(e)) => {
            tracing::error!("Runner error: {}", e);
            eprintln!("Error: {}", e);
            1
        }
        Err(e) => {
            tracing::error!("Job task panicked: {}", e);
            eprintln!("Error: job task panicked: {}", e);
            1
        }
    }
}
