use crate::common::interface::item::SearchItem;
use crate::infra::db;
use std::path::Path;

pub fn search(
    db_path: &Path,
    search_query: &str,
    limit: u32,
    offset: u32,
) -> Result<Vec<SearchItem>, Box<dyn std::error::Error>> {
    let conn = db::init(&db_path)?;
    // Pass the raw query directly - the FTS5 function will handle formatting
    let items = db::search_items(&conn, search_query, limit, offset)?;
    Ok(items)
}
