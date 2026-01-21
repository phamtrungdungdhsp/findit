use std::process::Command;

pub fn open_path(path: String) -> Result<(), String> {
    Command::new("cmd")
        .args(["/C", "start", "", &path])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn open_terminal(path: String) -> Result<(), String> {
    let folder_path = if std::path::Path::new(&path).is_dir() {
        path
    } else {
        std::path::Path::new(&path)
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    };

    if folder_path.is_empty() {
        return Err("Invalid path".to_string());
    }

    Command::new("cmd")
        .args(["/C", "start", "cmd", "/K", "cd /d", &folder_path])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn show_in_folder(path: String) -> Result<(), String> {
    Command::new("explorer")
        .args(["/select,", &path])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn open_with_vscode(path: String) -> Result<(), String> {
    // Determine the directory to open
    let target_dir = if std::path::Path::new(&path).is_dir() {
        path
    } else {
        // If it's a file, get the parent directory
        std::path::Path::new(&path)
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    };

    if target_dir.is_empty() {
        return Err("Invalid path".to_string());
    }

    // Change directory and run "code ."
    Command::new("cmd")
        .args(["/C", &format!("cd /d \"{}\" && code .", target_dir)])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
