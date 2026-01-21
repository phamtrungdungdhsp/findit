# Search Performance Test

This test evaluates the performance of the search function with real data from your system.

## How to Run

```bash
# Run the test (it will scan C:\Users by default)
cargo test --test search_performance_test -- --ignored --nocapture
```

## Customizing the Scan Path

Edit the test file and change this line to scan a different directory:

```rust
let scan_path = PathBuf::from("C:\\Users");  // Change this to your desired path
```

Recommended paths for testing:
- `"C:\\Users\\YourUsername\\Documents"` - Your documents folder
- `"C:\\Users\\YourUsername\\Desktop"` - Your desktop
- `"D:\\Projects"` - A specific project directory
- `"."` - Current directory

## What the Test Does

1. **Scans a directory** - Uses `scan_and_save` to index files into a temporary database
2. **Runs multiple search queries** - Tests various query patterns (empty, single char, common words, etc.)
3. **Measures performance** - Tracks:
   - Search time (milliseconds)
   - Memory usage (MB)
   - Results returned
   - Items per second throughput
4. **Provides analysis** - Gives performance ratings and optimization suggestions

## Output Details

The test logs:
- **Scan phase**: Time taken to index files, total items found
- **Search results table**: For each query shows limit, offset, results count, time, memory, throughput
- **Summary statistics**: Average search time, peak memory, total results
- **Database statistics**: File size, bytes per item
- **Performance analysis**: Ratings (Excellent/Good/Fair/Slow) with thresholds
- **Optimization suggestions**: Specific recommendations based on results

## Performance Thresholds

### Search Time
- ✓ **Excellent**: < 10ms average
- ✓ **Good**: < 50ms average
- ⚠ **Fair**: < 100ms average
- ✗ **Slow**: > 100ms average

### Memory Usage
- ✓ **Excellent**: < 50MB peak
- ✓ **Good**: < 100MB peak
- ⚠ **High**: > 100MB peak

## Example Output

```
================================================================================
SEARCH PERFORMANCE TEST WITH REAL DATA
================================================================================

📂 Scanning directory: "C:\\Users\\YourName\\Documents"
⚙️  Max depth: 3, Batch size: 1000

Scanning "C:\\Users\\YourName\\Documents" and saving to "C:\\Users\\..\\search_performance_test.db"
Finished scanning "C:\\Users\\YourName\\Documents", total items: 1234
✓ Scan completed in 2.34s
✓ Total items indexed: 1234

🔍 Running search performance tests...

------------------------------------------------------------------------------------------------------------------------
Query                |      Limit |       Offset |         Results |   Time (ms) |  Memory (MB) |      Items/sec
------------------------------------------------------------------------------------------------------------------------
Empty query          |         10 |            0 |              10 |         2.34 |           45 |           4273
Single char          |         50 |            0 |              50 |         3.21 |           45 |          15576
Common word          |        100 |            0 |              87 |         4.12 |           46 |          21117
...

📊 SUMMARY STATISTICS
--------------------------------------------------------------------------------
Total items in database:      1234
Total searches performed:     11
Total results returned:       456
Total search time:            34.56ms
Average search time:          3.14ms
Peak memory usage:            46 MB
Average results per search:   41.5

💾 DATABASE STATISTICS
--------------------------------------------------------------------------------
Database file size:           2 MB
Database path:                "C:\\Users\\...\\search_performance_test.db"
Avg bytes per item:           1620 bytes

⚡ PERFORMANCE ANALYSIS
--------------------------------------------------------------------------------
✓ EXCELLENT: Average search time < 10ms
✓ EXCELLENT: Peak memory usage < 50MB

📈 INDEXING THROUGHPUT
--------------------------------------------------------------------------------
Items indexed per second:     527

💡 OPTIMIZATION SUGGESTIONS
--------------------------------------------------------------------------------
(Suggestions appear here based on results)

================================================================================
```

## Troubleshooting

### Permission Denied
If you get permission errors, try scanning a directory you own:
```rust
let scan_path = PathBuf::from("C:\\Users\\YourUsername\\Documents");
```

### No Items Found
Make sure the path exists and contains files with supported extensions.

### Test Takes Too Long
Reduce the max_depth or scan a smaller directory:
```rust
let config = CrawlConfig {
    max_depth: 2,  // Reduce from 3 to 2
    ..Default::default()
};
```
