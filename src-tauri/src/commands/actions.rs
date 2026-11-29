use crate::models::ProgressEvent;
use crate::services::pipeline;
use tauri::{command, ipc::Channel};

#[command]
pub async fn run_action(
    action_id: String,
    paths: Vec<String>,
    on_progress: Channel<ProgressEvent>,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        pipeline::execute(&action_id, &paths, &on_progress)
    })
    .await
    .map_err(|e| e.to_string())?
}