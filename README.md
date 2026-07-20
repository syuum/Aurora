# Aurora TDE - Terminal Desktop Environment

![License](https://img.shields.io/badge/license-MIT%2FApache-blue)
![Rust](https://img.shields.io/badge/rust-2024%20edition-orange)
![Platform](https://img.shields.io/badge/platform-Linux%2FmacOS%2FWindows-brightgreen)

**Aurora TDE** is a next-generation Terminal Desktop Environment that brings GUI desktop experience to the terminal. It combines the simplicity of CLI with the power of a full-featured desktop environment, featuring plugin support, multi-window management, and multimedia capabilities.

## 🎯 Features

- **Multi-Window Management**: Floating and tiling window layouts
- **Plugin System**: Support for Rust, Lua, JavaScript, WASM
- **Theme Engine**: Real-time theme switching with JSON configuration
- **Workspace Management**: Save and restore entire workspace layouts
- **Terminal Emulator**: Full PTY support with split and SSH capabilities
- **Built-in Apps**: Explorer, Dashboard, Media Player, Markdown Viewer, Text Editor
- **Event System**: Async pub/sub for plugin communication
- **Plugin Marketplace**: Discover and install plugins easily
- **SSH Remote**: Sync windows and theme over SSH
- **Cross-Platform**: Windows, Linux, macOS support

## 📋 Requirements

### Minimum

- **Rust**: 1.80.0 or later (2024 edition)
- **Cargo**: Latest stable
- **Terminal**: 256-color support (recommended)

### Recommended

- **OS**: Linux (primary development)
- **Display**: UTF-8 capable terminal
- **GPU**: For optimal rendering performance

### Per-Platform

**Linux**
- libxcb development libraries
- pkg-config

**macOS**
- Xcode Command Line Tools
- macOS 11.0+

**Windows**
- Windows 10+ with ConPTY support
- Visual Studio Build Tools (optional, MSVC toolchain)

## 🚀 Quick Start

### 1. Clone Repository

```bash
git clone https://github.com/syuumaimikan/aurora-tde.git
cd aurora-tde
```

### 2. Build from Source

```bash
# Development build (faster compilation, slower runtime)
cargo build

# Release build (slower compilation, optimized runtime)
cargo build --release
```

### 3. Run Aurora

```bash
# Using cargo
cargo run --release

# Or directly run the binary
./target/release/aurora-app
```

### 4. First Launch

On first launch, Aurora will:
1. Create `~/.config/aurora/` directory structure
2. Initialize default configuration
3. Load built-in theme
4. Create default workspace

## 📁 Project Structure

```
aurora-tde/
├── Cargo.toml                 # Workspace root
├── Cargo.lock                 # Dependency lock file
│
├── aurora-core/               # Core types and event system
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── error.rs           # Error types and handling
│       ├── event/
│       │   ├── mod.rs         # Event system exports
│       │   ├── bus.rs         # EventBus implementation
│       │   └── types.rs       # Event type definitions
│       └── types/
│           ├── mod.rs
│           ├── window.rs      # Window types and traits
│           ├── theme.rs       # Theme configuration
│           ├── plugin.rs      # Plugin metadata
│           └── workspace.rs   # Workspace layout
│
├── aurora-renderer/           # Terminal rendering
│   ├── Cargo.toml
│   └── src/
│
├── aurora-wm/                 # Window manager
│   ├── Cargo.toml
│   └── src/
│
├── aurora-terminal/           # Terminal emulator
│   ├── Cargo.toml
│   └── src/
│
├── aurora-plugin-host/        # Plugin system
│   ├── Cargo.toml
│   └── src/
│
├── aurora-theme/              # Theme engine
│   ├── Cargo.toml
│   └── src/
│
├── aurora-marketplace/        # Plugin marketplace
│   ├── Cargo.toml
│   └── src/
│
├── aurora-cli/                # CLI tools
│   ├── Cargo.toml
│   └── src/
│       └── main.rs            # aurora command
│
├── aurora-app/                # Main application
│   ├── Cargo.toml
│   └── src/
│       └── main.rs            # Application entry point
│
├── ARCHITECTURE.md            # System design document
├── CONTRIBUTING.md            # Contribution guidelines
└── LICENSE                     # MIT/Apache-2.0
```

## 🛠️ Development Setup

### 1. Install Dependencies

**Ubuntu/Debian**
```bash
sudo apt-get install -y \
  libxcb1 libxcb-render0 libxcb-shape0 libxcb-xfixes0 \
  libxcb-xinerama0 libxcb-xrandr0 libxcb-xinput0 \
  pkg-config build-essential
```

**Fedora**
```bash
sudo dnf install -y \
  libxcb-devel xcb-util xcb-util-devel \
  libxcb libxcb-renderutil \
  pkg-config gcc
```

**macOS**
```bash
brew install pkg-config
xcode-select --install  # If not already installed
```

**Windows**
```powershell
# Using scoop or chocolatey
scoop install rustup msvc-runtime
# Or download Visual Studio Build Tools
```

### 2. Setup Development Environment

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add nightly toolchain (optional, for bleeding-edge features)
rustup toolchain install nightly

# Install development tools
cargo install cargo-watch        # Auto-rebuild on file changes
cargo install cargo-expand       # Expand macros for debugging
cargo install cargo-flamegraph   # Performance profiling
```

### 3. Run Tests

```bash
# Run all tests
cargo test --workspace

# Run tests with output
cargo test --workspace -- --nocapture

# Run specific test
cargo test --package aurora-core event_bus --lib

# Run tests with coverage (requires tarpaulin)
cargo tarpaulin --workspace --out Html
```

### 4. Code Quality Checks

```bash
# Format code
cargo fmt --all

# Check formatting
cargo fmt --all -- --check

# Lint with Clippy (must have 0 warnings!)
cargo clippy --workspace -- -D warnings

# Full audit
cargo audit
```

### 5. Watch Mode Development

```bash
# Auto-rebuild on changes
cargo watch -x build

# Auto-test on changes
cargo watch -x test

# Auto-check on changes
cargo watch -x clippy
```

## 📚 Documentation

### Module Documentation

```bash
# Generate and open documentation
cargo doc --open

# For specific crate
cargo doc --package aurora-core --open
```

### Reading Code

1. Start with `ARCHITECTURE.md` for system overview
2. Read `aurora-core/src/lib.rs` for type definitions
3. Explore `aurora-core/src/event/bus.rs` for event system
4. Check test files (`#[cfg(test)]` modules) for usage examples

## 🔌 Plugin Development

### Create a Plugin (Rust)

```bash
# Create new plugin
cargo new --lib plugins/my-plugin
cd plugins/my-plugin

# Add aurora-core dependency
cargo add aurora-core
```

### Plugin Example

```rust
use aurora_core::plugin::{Plugin, PluginContext};

pub struct MyPlugin;

#[no_mangle]
pub extern "C" fn create_plugin() -> Box<dyn Plugin> {
    Box::new(MyPlugin)
}

impl Plugin for MyPlugin {
    fn name(&self) -> &str {
        "my-plugin"
    }

    fn initialize(&mut self, _ctx: &PluginContext) {
        println!("Plugin initialized!");
    }
}
```

### Build and Test

```bash
# Build plugin
cargo build --release

# Test plugin
cargo test

# Install to Aurora
aurora plugin install target/release/libmy_plugin.so
```

## 🚀 Command Line Usage

### Aurora CLI

```bash
# Show version
aurora --version

# Show help
aurora --help

# Run with specific config
aurora --config ~/.config/aurora/custom.toml

# Verbose output
aurora -vvv

# Launch specific workspace
aurora --workspace workspace-name
```

### Plugin Management

```bash
# List installed plugins
aurora plugin list

# Search marketplace
aurora plugin search name

# Install plugin
aurora plugin install plugin-name
# Or from repository
aurora plugin install github:user/repo

# Update plugin
aurora plugin update plugin-name

# Remove plugin
aurora plugin remove plugin-name

# Show plugin info
aurora plugin info plugin-name
```

### Workspace Management

```bash
# List workspaces
aurora workspace list

# Create workspace
aurora workspace create my-workspace

# Delete workspace
aurora workspace delete my-workspace

# Export workspace
aurora workspace export my-workspace > workspace.json

# Import workspace
aurora workspace import < workspace.json
```

## ⚙️ Configuration

### Config File Location

- **Linux/macOS**: `~/.config/aurora/`
- **Windows**: `%APPDATA%\aurora\`

### Main Configuration File

**`config.toml`**
```toml
[core]
theme = "default"
language = "en"
startup_workspace = "default"

[ui]
enable_animations = true
frame_rate = 60
window_border = "rounded"

[plugins]
auto_load = true
sandbox_enabled = true

[performance]
gpu_rendering = true
max_memory_mb = 512

[dev]
debug_mode = false
log_level = "info"
```

### Theme Configuration

**`themes/default.json`**
```json
{
  "name": "default",
  "version": "1.0.0",
  "colors": {
    "background": "#1e1e1e",
    "foreground": "#e0e0e0",
    "primary": "#007acc",
    "accent": "#ff6b6b",
    "success": "#4ec9b0",
    "warning": "#dcdcaa",
    "error": "#f48771"
  },
  "ui": {
    "border_radius": 4,
    "shadow_blur": 8,
    "animation_duration": 200
  }
}
```

## 🧪 Testing

### Running Tests

```bash
# All tests
cargo test --workspace

# Specific crate
cargo test --package aurora-core

# Specific module
cargo test --lib event_bus

# Integration tests
cargo test --test '*'

# With logging
RUST_LOG=debug cargo test -- --nocapture
```

### Test Coverage

```bash
# Install tarpaulin
cargo install cargo-tarpaulin

# Generate coverage
cargo tarpaulin --workspace --out Html --output-dir coverage

# View coverage
open coverage/index.html
```

## 📊 Performance Profiling

### CPU Profiling

```bash
# Install flamegraph
cargo install flamegraph

# Profile application
cargo flamegraph --bin aurora-app

# View result
open flamegraph.svg
```

### Memory Profiling

```bash
# Linux with valgrind
valgrind --leak-check=full \
  ./target/release/aurora-app

# macOS with Instruments
cargo instruments -t "Allocations" --release
```

## 🐛 Debugging

### Enable Debug Logging

```bash
# RUST_LOG environment variable
RUST_LOG=debug cargo run
RUST_LOG=aurora_core=debug,aurora_wm=trace cargo run

# Or in config
[dev]
log_level = "debug"
```

### GDB Debugging

```bash
# Build with debug info
cargo build

# Start GDB
gdb ./target/debug/aurora-app

# Common commands
(gdb) run
(gdb) backtrace
(gdb) break main
(gdb) continue
```

### LLDB Debugging (macOS)

```bash
# Start LLDB
lldb ./target/debug/aurora-app

# Common commands
(lldb) run
(lldb) bt
(lldb) breakpoint set -n main
(lldb) continue
```

## 🔄 Continuous Integration

The project uses GitHub Actions for CI/CD:

- **Tests**: Run on every push to main/develop
- **Clippy**: Enforce zero warnings
- **Formatting**: Check with `cargo fmt`
- **Coverage**: Maintain minimum coverage

## 📝 Contributing

Please see [CONTRIBUTING.md](CONTRIBUTING.md) for:

- Code style guidelines
- Commit message format
- Pull request process
- Development workflow

## 📦 Building Releases

### Create Release Binary

```bash
# Build optimized release
cargo build --release

# Binary location
./target/release/aurora-app

# Create distribution archive
tar czf aurora-x86_64-linux.tar.gz \
  -C target/release aurora-app
```

### Cross-Compilation

```bash
# Install cross
cargo install cross

# Build for different target
cross build --release --target x86_64-pc-windows-gnu
cross build --release --target aarch64-unknown-linux-gnu
cross build --release --target x86_64-apple-darwin
```

## 🗺️ Roadmap

| Phase | Status | Focus |
|-------|--------|-------|
| 0 | ✅ In Progress | Core types, EventBus, Error handling |
| 1 | 📋 Planned | ANSI renderer with differential drawing |
| 2 | 📋 Planned | Window Manager (floating layout) |
| 3 | 📋 Planned | Terminal emulator integration |
| 4 | 📋 Planned | Theme engine + Workspace persistence |
| 5 | 📋 Planned | Plugin host (Rust cdylib) |
| 6 | 📋 Planned | Lua/JavaScript/WASM plugins |
| 7 | 📋 Planned | Explorer, Dashboard apps |
| 8 | 📋 Planned | Plugin marketplace |
| 9 | 📋 Planned | SSH remote workspace |
| 10 | 📋 Planned | GPU rendering, advanced media |

See [ARCHITECTURE.md](ARCHITECTURE.md) for detailed phase information.

## 🆘 Troubleshooting

### Build Issues

**"error: linker `cc` not found"**
```bash
# Ubuntu/Debian
sudo apt-get install build-essential

# macOS
xcode-select --install

# Windows
# Install Visual Studio Build Tools
```

**"error: could not find native static library"**
```bash
# Reinstall system dependencies
# Ubuntu
sudo apt-get install --reinstall libxcb-devel

# Then clean and rebuild
cargo clean
cargo build --release
```

### Runtime Issues

**"Terminal rendering looks corrupted"**
- Ensure terminal supports 256 colors: `echo $TERM`
- Try: `export TERM=xterm-256color`
- Update terminal emulator to latest version

**"Plugin failed to load"**
- Check plugin compatibility: `aurora plugin info plugin-name`
- Enable debug logging: `RUST_LOG=debug aurora`
- Check plugin permissions: `ls -la ~/.config/aurora/plugins/`

**"High CPU usage"**
- Reduce frame rate in config: `frame_rate = 30`
- Disable GPU rendering: `gpu_rendering = false`
- Check active plugins: `aurora plugin list`

## 📞 Support

- **Issues**: [GitHub Issues](https://github.com/syuumaimikan/aurora-tde/issues)
- **Discussions**: [GitHub Discussions](https://github.com/syuumaimikan/aurora-tde/discussions)
- **Wiki**: [GitHub Wiki](https://github.com/syuumaimikan/aurora-tde/wiki)

## 📄 License

This project is dual-licensed under:

- **MIT License** - See [LICENSE-MIT](LICENSE-MIT)
- **Apache License 2.0** - See [LICENSE-APACHE](LICENSE-APACHE)

You may choose either license for your use of this project.

## 🙏 Acknowledgments

- Inspired by VSCode, Windows 11, KDE Plasma, and Hyprland
- Built with the Rust community's excellent ecosystem
- Special thanks to all contributors and users

## 🔗 Related Projects

- [Tauri](https://tauri.app/) - Desktop app framework
- [Ratatui](https://github.com/ratatui-org/ratatui) - TUI framework
- [Bevy](https://bevyengine.org/) - Game engine (potential GPU rendering)
- [Wgpu](https://wgpu.rs/) - Graphics library

---

**Let's build the future of terminal environments together!** 🚀
