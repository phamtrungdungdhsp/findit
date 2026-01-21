use rusqlite::{params, Connection, Result, Transaction};
use std::path::Path;

use crate::common::interface::item::{ItemType, SearchItem};

pub fn init(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA cache_size = -64000;
         PRAGMA temp_store = MEMORY;",
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS search_items (
              id              TEXT PRIMARY KEY,
              title           TEXT NOT NULL,
              path            TEXT NOT NULL,
              item_type      TEXT NOT NULL,
              icon            TEXT,
              keywords        TEXT,
              last_modified   INTEGER,
              category        TEXT,
              size            INTEGER
          )",
        [],
    )?;
    
    Ok(conn)
}

pub fn init_fresh(path: &Path) -> Result<Connection> {
    let conn = init(path)?;
    conn.execute("DELETE FROM search_items", [])?;
    Ok(conn)
}

pub fn create_indexes(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_title ON search_items(title);
         CREATE INDEX IF NOT EXISTS idx_item_type ON search_items(item_type);
         CREATE INDEX IF NOT EXISTS idx_category ON search_items(category);
         CREATE INDEX IF NOT EXISTS idx_keywords ON search_items(keywords);
         CREATE INDEX IF NOT EXISTS idx_last_modified ON search_items(last_modified);
         CREATE INDEX IF NOT EXISTS idx_size ON search_items(size);
         CREATE INDEX IF NOT EXISTS idx_composite_search ON search_items(title, keywords, category);",
    )?;
    
    Ok(())
}

pub fn insert_batch(tx: &mut Transaction, items: &[SearchItem]) -> Result<usize> {
    {
        let mut stmt = tx.prepare_cached(
            "INSERT INTO search_items (title, path, item_type, icon, keywords, last_modified, category, size)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)"
        )?;

        for item in items {
            let keywords = item.keywords.join(",");
            stmt.execute(params![
                item.title,
                item.path,
                item.item_type.as_str(),
                item.icon,
                keywords,
                item.last_modified,
                item.category,
                item.size.map(|s| s as i64),
            ])?;
        }
    }

    Ok(items.len())
}

pub fn search_items(
    conn: &Connection,
    query: &str,
    limit: u32,
    offset: u32,
) -> Result<Vec<SearchItem>> {
    if query.trim().is_empty() {
        return Ok(vec![]);
    }

    let mut stmt = conn.prepare(
        "SELECT title, path, item_type, icon, keywords, last_modified, category, size, id
         FROM search_items
         WHERE title LIKE ?1 OR keywords LIKE ?1 OR category LIKE ?1 OR path LIKE ?1
         ORDER BY 
           CASE 
             WHEN title LIKE ?2 THEN 1
             WHEN title LIKE ?1 THEN 2
             WHEN keywords LIKE ?1 THEN 3
             ELSE 4
           END,
           title
         LIMIT ?3 OFFSET ?4",
    )?;

    let pattern = format!("%{}%", query);
    let exact_pattern = format!("{}%", query);
    let rows = stmt.query_map(params![pattern, exact_pattern, limit, offset], |row| {
        let keywords_str: String = row.get(4)?;
        let item_type_str: String = row.get(2)?;
        Ok(SearchItem {
            title: row.get(0)?,
            path: row.get(1)?,
            item_type: ItemType::from_str(&item_type_str),
            icon: row.get(3)?,
            keywords: if keywords_str.is_empty() { 
                vec![] 
            } else { 
                keywords_str.split(',').map(String::from).collect() 
            },
            last_modified: row.get(5)?,
            category: row.get(6)?,
            size: row.get::<_, Option<i64>>(7)?.map(|s| s as u64),
            id: row.get(8)?,
        })
    })?;
    rows.collect()
}

