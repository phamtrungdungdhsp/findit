use crate::common::interface::item::CrawlConfig;
use crate::infra::{db, fs};
use std::path::Path;

pub fn scan_and_save(
    scan_path: &Path,
    db_path: &Path,
    config: &CrawlConfig,
) -> Result<usize, Box<dyn std::error::Error>> {
    println!("Scanning {:?} and saving to {:?}", scan_path, db_path);
    let mut conn = db::init_fresh(db_path)?;
    let rx = fs::scan(scan_path, config);
    
    let mut tx = conn.transaction()?;
    let mut total = 0;
    for batch in rx {
        total += db::insert_batch(&mut tx, &batch)?;
    }
    tx.commit()?;
    db::create_indexes(&conn)?;
    
    println!("Finished scanning {:?}, total items: {}", scan_path, total);
    Ok(total)
}