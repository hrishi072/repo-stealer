#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use repo_stealer_app::{Action, Engine, ItemPage, PlanPage, Status};
use std::sync::Arc;
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;
#[cfg(target_os = "linux")]
mod profile;

#[tauri::command]
fn get_status(engine: State<'_, Arc<Engine>>) -> Result<Status, String> {
    engine.status()
}
#[tauri::command]
fn get_workflows(
    engine: State<'_, Arc<Engine>>,
    offset: usize,
    limit: usize,
) -> Result<repo_stealer_app::WorkflowOverview, String> {
    engine.workflows(offset, limit)
}
#[tauri::command]
fn get_refresh_queue(
    engine: State<'_, Arc<Engine>>,
    id: String,
) -> Result<repo_stealer_app::WorkflowView, String> {
    engine.refresh_queue(&id)
}
#[tauri::command]
fn pause_queue(engine: State<'_, Arc<Engine>>, expected_job: u64) -> Result<(), String> {
    engine.pause_queue(expected_job)
}
#[tauri::command]
fn get_items(
    engine: State<'_, Arc<Engine>>,
    query: String,
    offset: usize,
    limit: usize,
    snapshots_only: Option<bool>,
) -> Result<ItemPage, String> {
    engine.record_items(&query, offset, limit, snapshots_only.unwrap_or(false))
}
#[tauri::command]
fn get_plan_rows(
    engine: State<'_, Arc<Engine>>,
    query: String,
    offset: usize,
    limit: usize,
) -> Result<PlanPage, String> {
    engine.plan_rows(&query, offset, limit)
}
#[tauri::command]
fn get_migration_history(
    engine: State<'_, Arc<Engine>>,
    offset: usize,
    limit: usize,
) -> Result<repo_stealer_app::HistoryPage, String> {
    engine.migration_history(offset, limit)
}
#[tauri::command]
async fn inspect_ssh_host(url: String) -> Result<Vec<repo_stealer_app::SshHostKey>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        repo_stealer_app::inspect_ssh_host(&url).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|_| "SSH host inspection stopped".to_owned())?
}
#[tauri::command]
async fn get_workspace_setup() -> Result<repo_stealer_app::WorkspaceSetup, String> {
    tauri::async_runtime::spawn_blocking(repo_stealer_app::workspace_setup)
        .await
        .map_err(|_| "Cannot inspect protected-storage setup".to_owned())
}
#[tauri::command]
fn start_job(
    engine: State<'_, Arc<Engine>>,
    action: Action,
    expected_vault: Option<String>,
) -> Result<u64, String> {
    match expected_vault {
        Some(path) => engine.inner().start_in_vault(action, &path),
        None => engine.inner().start(action),
    }
}
#[tauri::command]
fn lock_vault(engine: State<'_, Arc<Engine>>) -> Result<(), String> {
    engine.lock()
}
#[tauri::command]
fn cancel_job(engine: State<'_, Arc<Engine>>, expected_job: Option<u64>) -> Result<(), String> {
    engine.cancel_owned(expected_job)
}

#[tauri::command]
async fn choose_path(app: tauri::AppHandle, purpose: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let dialog = app.dialog().file();
        let selected = match purpose.as_str() {
            "directory" => dialog.blocking_pick_folder(),
            "backup_open" => dialog
                .add_filter("Repo Stealer backup", &["rsbackup"])
                .blocking_pick_file(),
            "backup_save" => dialog
                .add_filter("Repo Stealer backup", &["rsbackup"])
                .set_file_name("repo-stealer.rsbackup")
                .blocking_save_file(),
            "workspace_save" => dialog
                .add_filter("Protected working storage", &["rsworkspace"])
                .set_file_name("working-storage.rsworkspace")
                .blocking_save_file(),
            "workspace_open" => dialog
                .add_filter("Protected working storage", &["rsworkspace"])
                .blocking_pick_file(),
            "key_open" => dialog.blocking_pick_file(),
            _ => return Err("Unsupported path dialog.".to_owned()),
        };
        selected
            .map(|file| {
                file.into_path()
                    .map_err(|_| "Choose a local filesystem path.".to_owned())
                    .and_then(|path| {
                        path.to_str()
                            .map(str::to_owned)
                            .ok_or_else(|| "This path is not valid UTF-8.".to_owned())
                    })
            })
            .transpose()
    })
    .await
    .map_err(|_| "The path dialog stopped unexpectedly.".to_owned())?
}

fn main() {
    #[allow(unused_mut)]
    let mut context = tauri::generate_context!();
    #[cfg(target_os = "linux")]
    let _profile = {
        let profile = profile::create().expect("cannot create private tmpfs browser storage");
        for window in &mut context.config_mut().app.windows {
            window.incognito = false;
            window.data_directory = Some(profile.path().to_owned());
        }
        profile // Retain the private directory until the event loop exits.
    };
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Arc::new(Engine::new()))
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                // A forced close has the same encrypted crash boundary as the
                // CLI. Request cancellation where supported before exit.
                let _ = window.state::<Arc<Engine>>().cancel();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_status,
            get_workflows,
            get_refresh_queue,
            pause_queue,
            get_items,
            get_plan_rows,
            get_migration_history,
            get_workspace_setup,
            inspect_ssh_host,
            start_job,
            lock_vault,
            cancel_job,
            choose_path
        ])
        .run(context)
        .expect("cannot start Repo Stealer desktop runtime");
}
