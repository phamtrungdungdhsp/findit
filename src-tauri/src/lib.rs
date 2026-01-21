use crate::{
    common::interface::item::{CrawlConfig, SearchItem},
    core::{drive_scan, searching},
};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
pub mod common;
pub mod core;
pub mod infra;

pub struct AppState {
    pub db_path: PathBuf,
    pub last_space_press: Mutex<Option<Instant>>,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn hide_window(window: tauri::Window) {
    println!("Hiding window");
    let _ = window.set_always_on_top(false);
    let _ = window.hide();
}

#[tauri::command]
fn show_window(window: tauri::Window) {
    println!("Showing window");
    let _ = window.show();
    let _ = window.set_always_on_top(true);
    let _ = window.set_focus();
    // Emit event for frontend to focus input
    let _ = window.emit("window-shown", ());
}

#[tauri::command]
fn search(
    search_str: String,
    limit: u32,
    offset: u32,
    state: tauri::State<AppState>,
) -> Vec<SearchItem> {
    searching::search(&state.db_path, &search_str, limit, offset).unwrap_or_default()
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    core::action::open_path(path)
}

#[tauri::command]
fn show_in_folder(path: String) -> Result<(), String> {
    core::action::show_in_folder(path)
}

#[tauri::command]
fn open_terminal(path: String) -> Result<(), String> {
    core::action::open_terminal(path)
}

#[tauri::command]
fn open_with_vscode(path: String) -> Result<(), String> {
    core::action::open_with_vscode(path)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app_handle, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        // Check if the shortcut is Ctrl+Space
                        // Available fields are: `mods`, `key`, `id`
                        if shortcut.mods == Modifiers::CONTROL && shortcut.key == Code::Space {
                            let state: State<AppState> = app_handle.state();
                            let mut last_press = state.last_space_press.lock().unwrap();
                            let now = Instant::now();

                            if let Some(last) = *last_press {
                                if now.duration_since(last) < Duration::from_millis(500) {
                                    // Double press detected
                                    if let Some(window) = app_handle.get_webview_window("main") {
                                        if window.is_visible().unwrap_or(false) {
                                            let _ = window.set_always_on_top(false);
                                            let _ = window.hide();
                                        } else {
                                            let _ = window.show();
                                            let _ = window.set_always_on_top(true);
                                            let _ = window.set_focus();
                                            // Emit a custom event to trigger input focus
                                            let _ = window.emit("window-shown", ());
                                        }
                                    }
                                    *last_press = None; // Reset
                                    return;
                                }
                            }
                            *last_press = Some(now);
                        }
                    }
                })
                .build(),
        )
        .setup(|app| {
            let app_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_dir)?;

            let db_path = app_dir.join("win_spotlight.db");

            let db_path_clone = db_path.clone();
            std::thread::spawn(move || {
                let config = CrawlConfig::default();
                for letter in b'C'..=b'Z' {
                    let drive_str = format!("{}:\\", letter as char);
                    let drive = std::path::Path::new(&drive_str);
                    if drive.exists() {
                        let _ = drive_scan::scan_and_save(drive, &db_path_clone, &config);
                    }
                }
            });

            app.manage(AppState {
                db_path,
                last_space_press: Mutex::new(None),
            });

            app.global_shortcut()
                .register(Shortcut::new(Some(Modifiers::CONTROL), Code::Space))?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            show_window,
            hide_window,
            search,
            open_path,
            show_in_folder,
            open_terminal,
            open_with_vscode
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
