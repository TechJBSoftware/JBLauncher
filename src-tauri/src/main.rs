#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod models;
mod platform;
mod services;
mod state;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutEvent, ShortcutState};

use state::AppState;

fn main() {
    let app_state = AppState::new();
    tauri::Builder::default()
        .manage(app_state)
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_bar(app, Vec::new());
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            app.global_shortcut().on_shortcut(
                "Alt+C",
                |app, _shortcut, event: ShortcutEvent| {
                    if event.state != ShortcutState::Pressed {
                        return;
                    }
                    show_bar(app, current_selection());
                },
            )?;

            let show = MenuItem::with_id(app, "show", "Abrir JB Launcher", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;

            let tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_bar(app, current_selection()),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        show_bar(app, current_selection());
                    }
                })
                .build(app)?;
            app.manage(tray);

            // La ventana ya se crea desde tauri.conf.json con label "main".
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.center();
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::context::plan_context,
            commands::actions::run_action,
            commands::actions::cancel_action,
            commands::history::get_history,
            commands::history::clear_history,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar JB Launcher");
}

fn current_selection() -> Vec<String> {
    #[cfg(windows)]
    {
        platform::windows::explorer::selected_files().unwrap_or_default()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

fn show_bar(app: &tauri::AppHandle, paths: Vec<String>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.center();
        let _ = window.set_focus();
        let _ = window.emit("jb://selection", paths);
    }
}