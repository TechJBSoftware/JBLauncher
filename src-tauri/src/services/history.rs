use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub timestamp: u64,
    pub action_id: String,
    pub action_label: String,
    pub files: Vec<String>,
    pub output: String,
    pub status: String,
    pub duration_ms: u64,
}

fn history_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_data_dir().ok()?;
    let _ = fs::create_dir_all(&dir);
    Some(dir.join("history.json"))
}

pub fn load(app: &tauri::AppHandle) -> Vec<HistoryEntry> {
    let Some(path) = history_path(app) else {
        return Vec::new();
    };
    let Ok(data) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

pub fn append(app: &tauri::AppHandle, entry: HistoryEntry) {
    let mut list = load(app);
    list.insert(0, entry);
    if list.len() > 200 {
        list.truncate(200);
    }
    if let Some(path) = history_path(app) {
        if let Ok(json) = serde_json::to_string_pretty(&list) {
            let _ = fs::write(path, json);
        }
    }
}

pub fn clear(app: &tauri::AppHandle) {
    if let Some(path) = history_path(app) {
        let _ = fs::write(path, "[]");
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn new_id() -> String {
    format!("h-{}", now_ms())
}