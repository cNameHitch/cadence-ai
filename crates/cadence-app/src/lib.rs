pub mod commands;
pub mod events;
pub mod state;

use state::AppState;

/// Build and configure the Tauri application.
///
/// Registers all IPC command handlers and initializes shared state.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            // Job commands
            commands::job::list_jobs,
            commands::job::get_job,
            commands::job::create_job,
            commands::job::update_job,
            commands::job::delete_job,
            commands::job::toggle_job,
            commands::job::run_job_now,
            // Pipeline commands
            commands::pipeline::list_pipelines,
            commands::pipeline::get_pipeline,
            commands::pipeline::create_pipeline,
            commands::pipeline::delete_pipeline,
            commands::pipeline::run_pipeline_now,
            // Project commands
            commands::project::list_projects,
            commands::project::get_project,
            commands::project::open_project,
            commands::project::remove_project,
            commands::project::set_active_project,
            // Library commands
            commands::library::list_global_library,
            commands::library::list_project_library,
            commands::library::add_library_item,
            // Launchd commands
            commands::launchd::get_launchd_status,
            commands::launchd::sync_launchd,
            commands::launchd::uninstall_launchd,
            // Log commands
            commands::logs::get_history,
            commands::logs::get_run_detail,
            commands::logs::get_terminal_logs,
            commands::logs::clear_terminal_logs,
            // Settings commands
            commands::settings::get_settings,
            commands::settings::update_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
