use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SearchItem {
    pub id: Option<String>,
    pub title: String,
    pub path: String,
    pub item_type: ItemType,
    pub icon: Option<String>,
    pub keywords: Vec<String>,
    pub last_modified: Option<i64>,
    pub category: Option<String>,
    pub size: Option<u64>,
}

impl ItemType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ItemType::File => "File",
            ItemType::Folder => "Folder",
            ItemType::Application => "Application",
            ItemType::SystemSetting => "SystemSetting",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "File" => ItemType::File,
            "Folder" => ItemType::Folder,
            "Application" => ItemType::Application,
            "SystemSetting" => ItemType::SystemSetting,
            _ => ItemType::File,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ItemType {
    File,
    Folder,
    Application,
    SystemSetting,
}

#[derive(Debug, Clone)]
pub struct CrawlConfig {
    pub max_depth: usize,
    pub max_file_size: u64,
    pub batch_size: usize,
    pub excluded_paths: Vec<String>,
    pub included_extensions: Vec<String>,
    pub scan_hidden: bool,
}

impl Default for CrawlConfig {
    fn default() -> Self {
        Self {
            max_depth: 8,
            max_file_size: 500 * 1024 * 1024, // 500 MB
            batch_size: 1000,
            excluded_paths: vec![
                "System Volume Information".to_string(),
                "$Recycle.Bin".to_string(),
                "Windows\\System32".to_string(),
                "Windows\\SysWOW64".to_string(),
                "PerfLogs".to_string(),
                "node_modules".to_string(),
                ".git".to_string(),
                "target".to_string(),
                "AppData\\Local\\Temp".to_string(),
            ],
            included_extensions: vec![
                // Documents
                "pdf", "doc", "docx", "txt", "md", "rtf", "xls", "xlsx", "ppt", "pptx",
                // Images
                "jpg", "jpeg", "png", "gif", "bmp", "svg", "webp", "ico", // Videos
                "mp4", "avi", "mov", "mkv", "wmv", "flv", "webm", // Audio
                "mp3", "wav", "flac", "m4a", "aac", "ogg", // Archives
                "zip", "rar", "7z", "tar", "gz", // Code
                "rs", "js", "ts", "py", "java", "cpp", "c", "html", "css", "json", "xml",
                // Executables
                "exe", "msi", "app",
            ]
            .into_iter()
            .map(|s| s.to_string())
            .collect(),
            scan_hidden: false,
        }
    }
}

#[derive(Debug, Default)]
pub struct CrawlStats {
  pub total_files: u64,
  pub total_folders: u64,
  pub total_size: u64,
  pub skipped_files: u64,
  pub errors: u64,
  pub start_time: Option<std::time::Instant>,
  pub end_time: Option<std::time::Instant>,
}

impl CrawlStats {
    pub fn new() -> Self {
        Self {
            start_time: Some(std::time::Instant::now()),
            ..Default::default()
        }
    }

    pub fn finish(&mut self) {
        self.end_time = Some(std::time::Instant::now());
    }

    pub fn duration(&self) -> Option<std::time::Duration> {
        match (self.start_time, self.end_time) {
            (Some(start), Some(end)) => Some(end - start),
            _ => None,
        }
    }
}