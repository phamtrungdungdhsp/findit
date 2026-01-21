# Win-Spotlight

A Windows desktop search application built with Tauri (Rust backend + web frontend).

## Project Structure

```
src-tauri/src/
├── main.rs              # Entry point, calls lib::run()
├── lib.rs               # Tauri app setup, command handlers
├── common/              # Shared data structures
│   └── interface/
│       └── item.rs      # SearchItem, ItemType, CrawlConfig, CrawlStats
├── core/                # Business logic orchestrator (TODO)
│   └── drive_scan.rs    # Will coordinate scanning and indexing
└── infra/               # Infrastructure providers
    ├── fs.rs            # Filesystem scanning with WalkDir
    └── db.rs            # Database operations (TODO)
```

## Architecture

Three-layer architecture:

1. **infra** - Low-level and external providers (filesystem, database)
2. **core** - Business logic orchestrator that coordinates infra providers
3. **common/interface** - Shared data structures used across layers
