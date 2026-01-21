use crate::{
    common::interface::item::{CrawlConfig, SearchItem},
    core::{drive_scan, searching},
};
use std::path::PathBuf;
use tauri::Manager;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
pub mod common;
pub mod core;
pub mod infra;

pub struct AppState {
    pub db_path: PathBuf,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn show_window(window: tauri::Window) {
    println!("Showing window");
    let _ = window.show();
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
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
            app.manage(AppState { db_path });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            show_window,
            search,
            open_path,
            show_in_folder,
            open_terminal
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
