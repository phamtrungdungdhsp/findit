use crate::common::interface::item::{CrawlConfig, ItemType, SearchItem};
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use walkdir::WalkDir;

pub fn scan(path: &Path, config: &CrawlConfig) -> Receiver<Vec<SearchItem>> {
    let (tx, rx) = mpsc::channel();
    let path = path.to_path_buf();
    let cfg = config.clone();
    thread::spawn(move || {
        let mut batch = Vec::with_capacity(cfg.batch_size);
        // for item in scan_file_and_folder_meta_data(&path, &cfg) {
        //   batch.push(item);
        //   if (batch.len() >= cfg.batch_size) {
        //     if tx.send(batch).is_err() {
        //       return;
        //     }
        //     batch = Vec::with_capacity(cfg.batch_size);
        //   }
        // }
        let mut iter = scan_file_and_folder_meta_data(&path, &cfg);
        loop {
            match iter.next() {
                Some(item) => {
                    batch.push(item);
                    if batch.len() >= cfg.batch_size {
                        let _ = tx.send(batch);
                        batch = Vec::with_capacity(cfg.batch_size);
                    }
                }
                None => {
                    if !batch.is_empty() {
                        let _ = tx.send(batch);
                    }
                    return;
                }
            }
        }
    });
    rx
}

fn scan_file_and_folder_meta_data<'a>(
    path: &'a Path,
    config: &'a CrawlConfig,
) -> impl Iterator<Item = SearchItem> + 'a {
    let walk = WalkDir::new(path)
        .max_depth(config.max_depth)
        .into_iter()
        .filter_entry(|entry| {
            if entry.file_type().is_dir() {
                let file_name = entry.file_name().to_string_lossy().to_lowercase();
                !config
                    .excluded_paths
                    .iter()
                    .any(|excluded| file_name.contains(&excluded.to_lowercase()))
            } else {
                true
            }
        })
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?;
            let path_str = entry.path().to_string_lossy().to_string();
            let file_name = entry.file_name().to_string_lossy().to_string();
            let item_type = if metadata.is_dir() {
                ItemType::Folder
            } else if metadata.is_file() {
                ItemType::File
            } else {
                ItemType::Application
            };

            Some(SearchItem {
                id: None,
                title: file_name,
                path: path_str,
                item_type,
                icon: None,
                keywords: vec![],
                last_modified: metadata.modified().ok().and_then(|t| {
                    t.duration_since(std::time::UNIX_EPOCH)
                        .ok()
                        .map(|d| d.as_secs() as i64)
                }),
                category: None,
                size: Some(metadata.len()),
            })
        });
    walk
}
