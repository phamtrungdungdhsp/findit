use std::path::PathBuf;
use std::time::Instant;
use sysinfo::{Pid, System};
use win_spotlight_lib::{
    common::interface::item::CrawlConfig,
    core::{drive_scan, searching},
};

/// Measure memory usage
fn get_memory_usage(sys: &mut System, pid: Pid) -> u64 {
    sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
    if let Some(process) = sys.process(pid) {
        process.memory() / 1_000_000 // Convert to MB
    } else {
        0
    }
}

/// Test search performance with real data from all drives
#[test]
#[ignore] // Run with: cargo test --test search_performance_test -- --ignored --nocapture
fn test_search_performance() {
    println!("\n{}", "=".repeat(80));
    println!("SEARCH PERFORMANCE TEST WITH ALL DRIVES DATA");
    println!("{}\n", "=".repeat(80));

    let db_path = std::env::temp_dir().join("search_performance_test.db");

    // Clean up existing database files
    let _ = std::fs::remove_file(&db_path);
    let _ = std::fs::remove_file(db_path.with_extension("db-wal"));
    let _ = std::fs::remove_file(db_path.with_extension("db-shm"));

    // Scan all available drives on the machine for comprehensive testing
    let config = CrawlConfig {
        max_depth: 8, // Slightly reduced depth for full drive scans
        batch_size: 10000,
        ..Default::default()
    };

    println!(
        "⚙️  Max depth: {}, Batch size: {}",
        config.max_depth, config.batch_size
    );
    println!("🔍 Detecting and scanning all available drives...\n");

    let scan_start = Instant::now();
    let mut total_items = 0usize;
    let mut scanned_drives = Vec::new();

    // Scan all available drives (C: through Z:)
    for letter in b'C'..=b'Z' {
        let drive_str = format!("{}:\\", letter as char);
        let drive_path = PathBuf::from(&drive_str);
        
        if drive_path.exists() {
            println!("📂 Scanning drive: {}", drive_str);
            let drive_start = Instant::now();
            
            match drive_scan::scan_and_save(&drive_path, &db_path, &config) {
                Ok(count) => {
                    println!("  ✓ {} items indexed in {:.2?}", count, drive_start.elapsed());
                    total_items += count;
                    scanned_drives.push((drive_str, count));
                }
                Err(e) => {
                    println!("  ✗ Scan failed for {}: {}", drive_str, e);
                    println!("    (This is normal if you don't have read access to this drive)\n");
                }
            }
        }
    }

    println!("\n📊 DRIVE SCAN SUMMARY");
    println!("{:-<50}", "");
    for (drive, count) in &scanned_drives {
        println!("{:<10}: {:>10} items", drive, count);
    }
    println!("{:-<50}", "");
    println!("✓ All drives scanned in {:.2?}", scan_start.elapsed());
    println!("✓ Total items indexed: {}\n", total_items);

    if total_items == 0 {
        println!("⚠ No items found. Skipping search tests.\n");
        return;
    }

    let mut sys = System::new();
    let pid = Pid::from_u32(std::process::id());

    // Test scenarios with different query patterns for large dataset performance testing
    let test_queries = vec![
        // Basic queries
        ("Empty query", "", 10, 0),
        ("Single char 'a'", "a", 50, 0),
        ("Single char 'e'", "e", 50, 0),
        // Common words (likely many results)
        ("Common: 'file'", "file", 100, 0),
        ("Common: 'user'", "user", 100, 0),
        ("Common: 'data'", "data", 100, 0),
        ("Common: 'app'", "app", 100, 0),
        // Specific terms (fewer results)
        ("Specific: 'document'", "document", 50, 0),
        ("Specific: 'download'", "download", 50, 0),
        ("Specific: 'picture'", "picture", 50, 0),
        ("Specific: 'music'", "music", 50, 0),
        // Partial matches
        ("Partial: 'doc'", "doc", 50, 0),
        ("Partial: 'prog'", "prog", 50, 0),
        ("Partial: 'sys'", "sys", 50, 0),
        // Case sensitivity tests
        ("Lowercase: 'test'", "test", 50, 0),
        ("Uppercase: 'TEST'", "TEST", 50, 0),
        ("Mixed: 'Test'", "Test", 50, 0),
        // Pagination tests (important for large datasets)
        ("Pagination: offset 0", "a", 20, 0),
        ("Pagination: offset 100", "a", 20, 100),
        ("Pagination: offset 500", "a", 20, 500),
        ("Pagination: offset 1000", "a", 20, 1000),
        ("Pagination: offset 5000", "a", 20, 5000),
        // Large result sets
        ("Large limit: 500", "a", 500, 0),
        ("Large limit: 1000", "a", 1000, 0),
        ("Large limit: 5000", "a", 5000, 0),
        // Edge cases
        ("Numbers: '123'", "123", 50, 0),
        ("Special: '.exe'", ".exe", 50, 0),
        ("Special: '.txt'", ".txt", 50, 0),
        ("Riot Games", "Riot Games", 50, 0),
        ("Adobe", "Adobe", 50, 0),
    ];

    println!("🔍 Running search performance tests...\n");
    println!("{:-<120}", "");
    println!(
        "{:<20} | {:>10} | {:>12} | {:>15} | {:>12} | {:>12} | {:>15}",
        "Query", "Limit", "Offset", "Results", "Time (ms)", "Memory (MB)", "Items/sec"
    );
    println!("{:-<120}", "");

    let mut total_search_time = std::time::Duration::ZERO;
    let mut total_results = 0;
    let mut peak_memory = 0u64;
    let num_queries = test_queries.len();

    for (description, query, limit, offset) in test_queries {
        let search_start = Instant::now();
        let results = match searching::search(&db_path, query, limit, offset) {
            Ok(r) => r,
            Err(e) => {
                println!("{:<20} | ERROR: {}", description, e);
                continue;
            }
        };
        let search_duration = search_start.elapsed();

        let mem_after = get_memory_usage(&mut sys, pid);
        peak_memory = peak_memory.max(mem_after);

        total_search_time += search_duration;
        total_results += results.len();

        let items_per_sec = if search_duration.as_secs_f64() > 0.0 {
            results.len() as f64 / search_duration.as_secs_f64()
        } else {
            0.0
        };

        println!(
            "{:<20} | {:>10} | {:>12} | {:>15} | {:>12.2} | {:>12} | {:>15.0}",
            description,
            limit,
            offset,
            results.len(),
            search_duration.as_secs_f64() * 1000.0,
            mem_after,
            items_per_sec
        );

        // Log first few results for verification
        if !results.is_empty() && results.len() <= 3 {
            for (idx, item) in results.iter().enumerate() {
                println!(
                    "    └─ Result {}: {} ({})",
                    idx + 1,
                    item.title,
                    item.item_type.as_str()
                );
            }
        }
    }

    println!("{:-<120}", "");

    // Summary statistics
    println!("\n📊 SUMMARY STATISTICS");
    println!("{:-<80}", "");
    println!("Total items in database:      {}", total_items);
    println!("Total searches performed:     {}", num_queries);
    println!("Total results returned:       {}", total_results);
    println!("Total search time:            {:.2?}", total_search_time);
    println!(
        "Average search time:          {:.2?}",
        total_search_time / num_queries as u32
    );
    println!("Peak memory usage:            {} MB", peak_memory);
    println!(
        "Average results per search:   {:.1}",
        total_results as f64 / num_queries as f64
    );

    // Database statistics
    if let Ok(metadata) = std::fs::metadata(&db_path) {
        println!("\n💾 DATABASE STATISTICS");
        println!("{:-<80}", "");
        println!(
            "Database file size:           {} MB",
            metadata.len() / 1_000_000
        );
        println!("Database path:                {:?}", db_path);
        println!(
            "Avg bytes per item:           {} bytes",
            metadata.len() / total_items.max(1) as u64
        );
    }

    // Performance analysis
    println!("\n⚡ PERFORMANCE ANALYSIS");
    println!("{:-<80}", "");
    let avg_time_ms = total_search_time.as_secs_f64() * 1000.0 / num_queries as f64;
    if avg_time_ms < 10.0 {
        println!("✓ EXCELLENT: Average search time < 10ms");
    } else if avg_time_ms < 50.0 {
        println!("✓ GOOD: Average search time < 50ms");
    } else if avg_time_ms < 100.0 {
        println!("⚠ FAIR: Average search time < 100ms");
    } else {
        println!("✗ SLOW: Average search time > 100ms - optimization needed");
    }

    if peak_memory < 50 {
        println!("✓ EXCELLENT: Peak memory usage < 50MB");
    } else if peak_memory < 100 {
        println!("✓ GOOD: Peak memory usage < 100MB");
    } else {
        println!("⚠ HIGH: Peak memory usage > 100MB - consider optimization");
    }

    // Throughput analysis
    let throughput = total_items as f64 / scan_start.elapsed().as_secs_f64();
    println!("\n📈 INDEXING THROUGHPUT");
    println!("{:-<80}", "");
    println!("Items indexed per second:     {:.0}", throughput);

    println!("\n💡 OPTIMIZATION SUGGESTIONS");
    println!("{:-<80}", "");
    if avg_time_ms > 50.0 {
        println!("• Consider adding more indexes (e.g., on keywords, path)");
        println!("• Use FTS (Full-Text Search) for better text matching");
    }
    if total_results as f64 / num_queries as f64 > 100.0 {
        println!("• Many queries return large result sets");
        println!("• Consider implementing result ranking/scoring");
    }
    if peak_memory > 100 {
        println!("• High memory usage detected");
        println!("• Consider streaming results or reducing batch sizes");
    }

    println!("\n{}\n", "=".repeat(80));

    // Cleanup
    println!("🧹 Cleaning up test database...");
    let _ = std::fs::remove_file(&db_path);
    let _ = std::fs::remove_file(db_path.with_extension("db-wal"));
    let _ = std::fs::remove_file(db_path.with_extension("db-shm"));
    println!("✓ Cleanup complete\n");
}
