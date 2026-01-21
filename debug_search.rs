use rusqlite::{params, Connection, Result};
use std::path::Path;

fn main() -> Result<()> {
    let db_path = "debug_test.db";
    
    // Initialize database
    let conn = Connection::open(db_path)?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA cache_size = -64000;
         PRAGMA temp_store = MEMORY;",
    )?;
    
    // Create table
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
    
    // Insert some test data
    conn.execute(
        "INSERT INTO search_items (id, title, path, item_type, icon, keywords, last_modified, category, size)
         VALUES ('1', 'test file.txt', 'C:\\users\\test\\file.txt', 'file', '', 'test,document', 1234567890, 'document', 1024)",
        [],
    )?;
    
    conn.execute(
        "INSERT INTO search_items (id, title, path, item_type, icon, keywords, last_modified, category, size)
         VALUES ('2', 'Adobe Photoshop', 'C:\\Program Files\\Adobe\\photoshop.exe', 'application', '', 'adobe,photo,editor', 1234567890, 'application', 104857600)",
        [],
    )?;
    
    // Test the search query exactly as in the original function
    let query = "test";
    println!("Searching for: '{}'", query);
    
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
    println!("Pattern: '{}', Exact pattern: '{}'", pattern, exact_pattern);
    
    let limit = 10u32;
    let offset = 0u32;
    
    let rows = stmt.query_map(params![pattern, exact_pattern, limit, offset], |row| {
        let title: String = row.get(0)?;
        println!("Found: {}", title);
        Ok(title)
    })?;
    
    let results: Vec<String> = rows.collect::<Result<Vec<_>, _>>()?;
    println!("Total results: {}", results.len());
    
    // Also try a simple query to see if the data is there
    println!("\nAll rows in table:");
    let mut stmt2 = conn.prepare("SELECT title FROM search_items")?;
    let rows2 = stmt2.query_map([], |row| {
        let title: String = row.get(0)?;
        println!("  {}", title);
        Ok(title)
    })?;
    let _: Vec<_> = rows2.collect::<Result<Vec<_>, _>>()?;
    
    Ok(())
}