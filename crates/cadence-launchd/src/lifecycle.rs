use std::path::Path;
use std::process::Command;
use crate::LaunchdError;

/// Load a plist into launchd.
pub fn load_agent(plist_path: &Path) -> Result<(), LaunchdError> {
    let output = Command::new("launchctl")
        .args(["load", "-w"])
        .arg(plist_path)
        .output()
        .map_err(|_| LaunchdError::LaunchctlNotFound)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        if stderr.contains("already loaded") || stderr.contains("service already loaded") {
            return Err(LaunchdError::AlreadyLoaded {
                label: plist_path.display().to_string(),
            });
        }
        return Err(LaunchdError::LaunchctlFailed { stderr });
    }

    Ok(())
}

/// Unload a plist from launchd.
pub fn unload_agent(plist_path: &Path) -> Result<(), LaunchdError> {
    let output = Command::new("launchctl")
        .args(["unload", "-w"])
        .arg(plist_path)
        .output()
        .map_err(|_| LaunchdError::LaunchctlNotFound)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        // Not an error if already unloaded
        if !stderr.contains("Could not find") && !stderr.contains("No such file") {
            return Err(LaunchdError::LaunchctlFailed { stderr });
        }
    }

    Ok(())
}

/// Trigger immediate execution of a loaded agent.
pub fn start_agent(label: &str) -> Result<(), LaunchdError> {
    let output = Command::new("launchctl")
        .args(["start", label])
        .output()
        .map_err(|_| LaunchdError::LaunchctlNotFound)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(LaunchdError::LaunchctlFailed { stderr });
    }

    Ok(())
}

/// Remove a plist file and unload it from launchd.
pub fn remove_agent(plist_path: &Path) -> Result<(), LaunchdError> {
    // Unload first (ignore errors if not loaded)
    let _ = unload_agent(plist_path);

    // Delete plist file
    if plist_path.exists() {
        std::fs::remove_file(plist_path)?;
    }

    Ok(())
}
