use crate::models::{ContextPlan, SelectedFile};
use crate::services::detector;
use tauri::command;

#[command]
pub fn plan_context(paths: Vec<String>) -> ContextPlan {
    let files = paths.into_iter().map(SelectedFile::from_path).collect();
    detector::plan(files)
}