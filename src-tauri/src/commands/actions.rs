use crate::models::ProgressEvent;
use crate::services::history;
use crate::services::pipeline;
use crate::state::AppState;
use tauri::{command, AppHandle, State};

#[command]
pub async fn run_action(
    app: AppHandle,
    action_id: String,
    paths: Vec<String>,
    on_progress: tauri::ipc::Channel<ProgressEvent>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    state.reset_cancel();
    let cancel = state.cancel.clone();
    let start = history::now_ms();
    let action_for_run = action_id.clone();
    let paths_for_run = paths.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        pipeline::execute(&action_for_run, &paths_for_run, &on_progress, Some(cancel))
    })
    .await
    .map_err(|e| e.to_string())?;

    let duration = history::now_ms().saturating_sub(start);
    let status = if result.is_ok() { "ok" } else { "error" };
    let label = action_id.clone();
    let entry = history::HistoryEntry {
        id: history::new_id(),
        timestamp: start,
        action_id: action_id.clone(),
        action_label: label,
        files: paths
            .iter()
            .map(|p| std::path::Path::new(p).file_name().unwrap_or_default().to_string_lossy().into_owned())
            .collect(),
        output: result.clone().unwrap_or_default(),
        status: status.into(),
        duration_ms: duration,
    };
    history::append(&app, entry);

    result
}

#[command]
pub fn cancel_action(state: State<'_, AppState>) {
    state.cancel();
}