# FindIt

A fast, lightweight file and application launcher for Windows built with Tauri and Svelte. Inspired by macOS Spotlight and Windows PowerToys Run, FindIt provides instant search across your entire system with a clean, minimal interface.

## ✨ Features

- **Lightning Fast Search**: Instantly search through files, folders, and applications across all drives
- **Global Hotkey**: Press `Ctrl + Space + Space` (double-tap) to open from anywhere
- **Always on Top**: Stays focused when open, ensuring quick access without distractions
- **Auto-hide**: Automatically hides when losing focus for seamless workflow
- **Multiple Actions**: Open files, show in folder, open terminal, or open in VS Code
- **Transparent UI**: Clean, modern interface that doesn't get in the way
- **Low Resource Usage**: Built with Rust for optimal performance

## 🚀 How to Use

1. **Launch FindIt**: Press `Ctrl + Space + Space` (double-tap Ctrl+Space quickly)
2. **Search**: Start typing to search for files, folders, or applications
3. **Navigate**: Use `↑` and `↓` arrow keys to navigate results
4. **Actions**:
   - `Enter`: Open the selected item
   - `Ctrl + F` or `Alt + F`: Show action menu for additional options
   - `Escape`: Close FindIt

### Action Menu Options
When you press `Ctrl + F` on a selected item:
- **Open**: Launch the file or application
- **Show in Folder**: Open the containing folder in File Explorer
- **Open Terminal**: Open Command Prompt in the item's directory
- **Open in VS Code**: Open the item or its parent folder in Visual Studio Code

## 🛠️ Development Setup

### Prerequisites
- [Node.js](https://nodejs.org/) (v18 or higher)
- [Rust](https://rustlang.org/tools/install)
- [pnpm](https://pnpm.io/installation)

### Running Locally

1. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd win-spotlight
   ```

2. **Install dependencies**:
   ```bash
   pnpm install
   ```

3. **Run in development mode**:
   ```bash
   pnpm tauri dev
   ```
   This will start the development server and launch the application with hot reload enabled.

### Building for Production

1. **Build the application**:
   ```bash
   pnpm tauri build
   ```

2. **Find your built application**:
   - **Executable**: `src-tauri/target/release/FindIt.exe`
   - **Windows Installer**: `src-tauri/target/release/bundle/msi/FindIt_0.1.0_x64_en-US.msi`
   - **NSIS Installer**: `src-tauri/target/release/bundle/nsis/FindIt_0.1.0_x64-setup.exe`

## 🏗️ Tech Stack

- **Frontend**: SvelteKit + TypeScript + Vite
- **Backend**: Rust + Tauri
- **Database**: SQLite (for file indexing)
- **UI**: Custom CSS with modern design
- **Global Shortcuts**: Tauri Plugin Global Shortcut

## 📁 Project Structure

```
├── src/                    # Svelte frontend
│   ├── routes/
│   │   ├── +layout.ts     # Layout configuration
│   │   └── +page.svelte   # Main search interface
│   └── app.html           # HTML template
├── src-tauri/             # Rust backend
│   ├── src/
│   │   ├── main.rs        # Entry point, calls lib::run()
│   │   ├── lib.rs         # Tauri app setup, command handlers
│   │   ├── common/        # Shared data structures
│   │   │   └── interface/
│   │   │       ├── mod.rs
│   │   │       └── item.rs # SearchItem, ItemType, CrawlConfig, CrawlStats
│   │   ├── core/          # Business logic orchestrator
│   │   │   ├── mod.rs
│   │   │   ├── action.rs  # File actions (open, terminal, VS Code)
│   │   │   ├── drive_scan.rs # Coordinates scanning and indexing
│   │   │   └── searching.rs  # Search logic and queries
│   │   └── infra/         # Infrastructure providers
│   │       ├── mod.rs
│   │       ├── fs.rs      # Filesystem scanning with WalkDir
│   │       └── db.rs      # Database operations and SQLite
│   ├── Cargo.toml        # Rust dependencies
│   ├── tauri.conf.json   # Tauri configuration
│   └── icons/            # Application icons
├── static/               # Static assets
├── package.json          # Node.js dependencies
├── svelte.config.js      # Svelte configuration
├── vite.config.js        # Vite build configuration
├── tsconfig.json         # TypeScript configuration
├── CLAUDE.md            # Architecture documentation
└── README.md            # This file
```

### Architecture

The project follows a **three-layer architecture**:

1. **infra** - Low-level and external providers (filesystem, database)
2. **core** - Business logic orchestrator that coordinates infra providers  
3. **common/interface** - Shared data structures used across layers

## 🎯 Roadmap

- [ ] Custom keyboard shortcuts
- [ ] Search result categorization
- [ ] Plugin system for custom actions
- [ ] Themes and customization
- [ ] Search history and favorites
- [ ] Network drive support
- [ ] Advanced search filters

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📄 License

MIT License - see the [LICENSE](LICENSE) file for details.

---

**Made with ❤️ using Tauri and Svelte**
