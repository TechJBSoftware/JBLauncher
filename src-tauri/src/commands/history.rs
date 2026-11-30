use crate::services::history;
use tauri::command;

#[command]
pub fn get_history(app: tauri::AppHandle) -> Vec<history::HistoryEntry> {
    history::load(&app)
}

#[command]
pub fn clear_history(app: tauri::AppHandle) {
    history::clear(&app);
}