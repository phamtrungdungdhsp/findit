use std::path::PathBuf;
use std::time::Instant;
use sysinfo::{Pid, System};
use win_spotlight_lib::{common::interface::item::CrawlConfig, core::drive_scan};


fn get_windows_drives() -> Vec<PathBuf> {
    let mut drives = Vec::new();
    for letter in b'A'..=b'Z' {
        let path = PathBuf::from(format!("{}:\\", letter as char));
        if path.exists() {
            drives.push(path);
        }
    }
    drives
}

#[test]
#[ignore]
fn bench_full_scan() {
    let drives = get_windows_drives();
    println!("Found drives: {:?}", drives);

    let db_path = std::env::temp_dir().join("bench_scan.db");
    let _ = std::fs::remove_file(&db_path);
    let _ = std::fs::remove_file(db_path.with_extension("db-wal"));
    let _ = std::fs::remove_file(db_path.with_extension("db-shm"));

    println!("Waiting 5s for cache to cool down...");
    std::thread::sleep(std::time::Duration::from_secs(5));

    let config = CrawlConfig::default();

    let mut sys = System::new();
    let pid = Pid::from_u32(std::process::id());

    let mut peak_memory_mb = 0u64;
    let mut cpu_samples: Vec<f32> = Vec::new();

    let start = Instant::now();
    let mut total_items = 0;

    for drive in &drives {
        println!("Scanning {:?}...", drive);
        let drive_start = Instant::now();

        match drive_scan::scan_and_save(drive, &db_path, &config) {
            Ok(count) => {
                sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
                if let Some(process) = sys.process(pid) {
                    let mem_mb = process.memory() / 1_000_000;
                    peak_memory_mb = peak_memory_mb.max(mem_mb);
                    cpu_samples.push(process.cpu_usage());
                }

                println!("  {} items in {:.2?}", count, drive_start.elapsed());
                total_items += count;
            }
            Err(e) => println!("  Error: {}", e),
        }
    }

    let elapsed = start.elapsed();
    let db_size = std::fs::metadata(&db_path)
        .map(|m| m.len() / 1_000_000)
        .unwrap_or(0);

    let avg_cpu = if cpu_samples.is_empty() {
        0.0
    } else {
        cpu_samples.iter().sum::<f32>() / cpu_samples.len() as f32
    };

    println!("\n=== Results ===");
    println!("Total items: {}", total_items);
    println!("Total time: {:.2?}", elapsed);
    println!(
        "Items/sec: {:.0}",
        total_items as f64 / elapsed.as_secs_f64()
    );
    println!("DB size: {} MB", db_size);
    println!("\n=== Resource Usage ===");
    println!("Peak memory: {} MB", peak_memory_mb);
    println!("Avg CPU: {:.1}%", avg_cpu);
}
