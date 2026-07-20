# Aurora TDE - Terminal Desktop Environment

## System Overview

Aurora is a next-generation Terminal Desktop Environment combining CLI simplicity with GUI desktop experience. It provides a plugin-based, multi-window, multimedia-capable platform running on Windows, Linux, and macOS.

### Core Philosophy
- **Everything is a Window**: All applications run as windows within the terminal environment
- **Plugin First**: Extensible through multiple language support (Rust, Lua, JavaScript, WASM)
- **Modern & Minimal**: VSCode + Windows11 + KDE + Hyprland aesthetic
- **Performance First**: 60 FPS rendering, GPU utilization, differential drawing

## System Architecture

```
┌─────────────────────────────────────────────────────────┐
│                     Aurora TDE                          │
├─────────────────────────────────────────────────────────┤
│  Launcher │ Notification │ Theme │ Settings │ Marketplace│
├─────────────────────────────────────────────────────────┤
│                    Plugin System                         │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐   │
│  │   Lua    │ │ JavaScript│ │   WASM   │ │   Rust   │   │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘   │
├─────────────────────────────────────────────────────────┤
│                  Window Manager                         │
│  ┌──────────────────────────────────────────────────┐  │
│  │ Floating Mode │ Tile Mode │ Workspace Manager    │  │
│  └──────────────────────────────────────────────────┘  │
├─────────────────────────────────────────────────────────┤
│               Core Services                             │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐  │
│  │ EventBus │ │ Renderer │ │ Terminal │ │ Network  │  │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘  │
├─────────────────────────────────────────────────────────┤
│            Cross-Platform Foundation                    │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐  │
│  │  Linux   │ │ Windows  │ │  macOS   │ │   WASM   │  │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘  │
└─────────────────────────────────────────────────────────┘
```

## Module Organization

```
aurora-tde/
├── aurora-core/              # Core types, error handling, event system
│   ├── src/
│   │   ├── lib.rs
│   │   ├── error.rs          # Error types and handling
│   │   ├── event/
│   │   │   ├── mod.rs
│   │   │   ├── bus.rs        # EventBus implementation
│   │   │   └── types.rs      # Event types
│   │   ├── types/
│   │   │   ├── mod.rs
│   │   │   ├── window.rs     # Window types
│   │   │   ├── theme.rs      # Theme types
│   │   │   ├── plugin.rs     # Plugin types
│   │   │   └── workspace.rs  # Workspace types
│   │   └── utils/
│   │       └── mod.rs
│   └── Cargo.toml
│
├── aurora-renderer/          # Terminal rendering engine
│   ├── src/
│   │   ├── lib.rs
│   │   ├── backend/
│   │   │   ├── mod.rs
│   │   │   ├── ansi.rs
│   │   │   └── terminal.rs
│   │   └── drawing/
│   │       └── mod.rs
│   └── Cargo.toml
│
├── aurora-wm/                # Window Manager
│   ├── src/
│   │   ├── lib.rs
│   │   ├── window.rs
│   │   ├── layout.rs
│   │   └── focus.rs
│   └── Cargo.toml
│
├── aurora-terminal/          # Terminal Emulator
│   ├── src/
│   │   ├── lib.rs
│   │   ├── pty.rs
│   │   └── buffer.rs
│   └── Cargo.toml
│
├── aurora-plugin-host/       # Plugin Management System
│   ├── src/
│   │   ├── lib.rs
│   │   ├── loader.rs
│   │   ├── sandbox.rs
│   │   └── api.rs
│   └── Cargo.toml
│
├── aurora-theme/             # Theme Engine
│   ├── src/
│   │   ├── lib.rs
│   │   ├── engine.rs
│   │   └── parser.rs
│   └── Cargo.toml
│
├── aurora-marketplace/       # Plugin Marketplace
│   ├── src/
│   │   ├── lib.rs
│   │   ├── registry.rs
│   │   └── download.rs
│   └── Cargo.toml
│
├── aurora-cli/               # CLI tools
│   ├── src/
│   │   ├── main.rs
│   │   └── commands/
│   └── Cargo.toml
│
└── aurora-app/               # Main application
    ├── src/
    │   ├── main.rs
    │   ├── app.rs
    │   └── config.rs
    └── Cargo.toml
```

## Event Flow Architecture

```
User Input (Keyboard/Mouse)
    │
    ▼
Input Handler
    │
    ├─────────────────────────────┐
    │                             │
    ▼                             ▼
EventBus              Window Manager
    │                             │
    ├──────────────────────────────┤
    │                             │
    ▼                             ▼
Plugins            Renderer
    │                             │
    └──────────────────────────────┤
                                 │
                                 ▼
                            Terminal Output
```

## Phase 0: Aurora Core

### Components

1. **Error Handling** (`error.rs`)
   - Custom error types with context
   - Result type alias
   - Error propagation macros

2. **Type Definitions** (`types/`)
   - Window types and traits
   - Theme configuration
   - Plugin metadata
   - Workspace layout
   - Event types

3. **Event System** (`event/`)
   - Async EventBus with publish/subscribe
   - Event routing
   - Subscriber management
   - Plugin event communication

4. **Utilities** (`utils/`)
   - Platform detection
   - Common helpers
   - Logging infrastructure

## Plugin Architecture

### Plugin Types

```
Plugin {
    metadata: PluginMetadata,
    manifest: PluginManifest,
    entry_point: Box<dyn PluginEntry>,
}

PluginMetadata {
    id: String,
    name: String,
    version: Version,
    author: String,
    description: String,
    dependencies: Vec<PluginDependency>,
    capabilities: Vec<Capability>,
}
```

### Plugin Lifecycle

```
1. Load Phase
   ├─ Verify signature
   ├─ Check dependencies
   └─ Parse manifest

2. Init Phase
   ├─ Initialize plugin
   ├─ Register commands
   ├─ Register windows
   └─ Setup event subscriptions

3. Run Phase
   ├─ Handle events
   ├─ Process commands
   └─ Update UI

4. Unload Phase
   ├─ Cleanup resources
   ├─ Unregister components
   └─ Save state
```

## Window Manager Design

### Window Model

```
Window {
    id: WindowId,
    title: String,
    position: (u16, u16),
    size: (u16, u16),
    state: WindowState,
    content: Box<dyn Drawable>,
    z_index: u32,
    focused: bool,
}

WindowState {
    Normal,
    Maximized,
    Fullscreen,
    Minimized,
    Hidden,
}
```

### Layout Modes

1. **Floating Mode**
   - Windows can be positioned freely
   - Manual resize and move
   - Z-index based ordering

2. **Tile Mode**
   - Automatic layout (BSP, Workspace)
   - No overlapping windows
   - Efficient space usage

## Renderer Design

### Rendering Pipeline

```
1. Virtual Buffer Construction
   ├─ Clear buffer
   ├─ Render windows
   ├─ Render overlays (notifications, menus)
   └─ Render UI elements (top bar, dock)

2. Diff Generation
   ├─ Compare with previous frame
   ├─ Identify changed cells
   └─ Generate minimal ANSI sequence

3. Terminal Output
   ├─ Write ANSI codes
   ├─ Flush output
   └─ Measure performance
```

### Image/Video Support

- **Auto-detection**: Kitty Graphics → Sixel → iTerm2 → Unicode fallback
- **Image Scaling**: Fit to terminal size
- **Video Preview**: FFmpeg-based thumbnail generation
- **Streaming**: Adaptive bitrate selection

## Marketplace Architecture

### Registry Structure

```json
{
  "plugins": [
    {
      "id": "plugin-id",
      "name": "Plugin Name",
      "version": "1.0.0",
      "author": "Author",
      "description": "Description",
      "repository": "https://github.com/...",
      "downloads": 1000,
      "rating": 4.5,
      "verified": true,
      "signature": "...",
      "assets": {
        "linux_x86_64": "https://...",
        "macos_aarch64": "https://...",
        "windows_x86_64": "https://..."
      }
    }
  ]
}
```

## Security Model

1. **Plugin Sandboxing**
   - Limited filesystem access
   - Network capability restrictions
   - Memory constraints
   - CPU time limits

2. **Capability System**
   - Users grant specific permissions
   - Fine-grained control
   - Audit trail

3. **Signature Verification**
   - Ed25519 signatures
   - Manifest verification
   - Developer reputation

## Performance Targets

- **Frame Rate**: 60 FPS consistent
- **Startup Time**: < 2 seconds
- **Plugin Load**: < 500ms per plugin
- **Memory**: < 100MB base + dynamic per window

## Testing Strategy

1. **Unit Tests**
   - Event system
   - Window manager logic
   - Theme parsing
   - Error handling

2. **Integration Tests**
   - Plugin loading
   - Event propagation
   - Multi-window scenarios
   - Workspace persistence

3. **End-to-End Tests**
   - Full application workflow
   - Cross-platform rendering
   - Performance benchmarks

## Implementation Roadmap

| Phase | Module | Duration | Status |
|-------|--------|----------|--------|
| 0 | aurora-core (types, EventBus, errors) | 1 week | In Progress |
| 1 | aurora-renderer (ANSI minimal) | 1 week | Planned |
| 2 | aurora-wm (Floating windows) | 1 week | Planned |
| 3 | aurora-terminal (PTY integration) | 1 week | Planned |
| 4 | aurora-theme + aurora-workspace | 1 week | Planned |
| 5 | aurora-plugin-host (Rust cdylib) | 2 weeks | Planned |
| 6 | Lua/JS/WASM plugins | 2 weeks | Planned |
| 7 | Built-in apps (Explorer, Dashboard) | 2 weeks | Planned |
| 8 | Marketplace | 1 week | Planned |
| 9 | SSH Remote Workspace | 1 week | Planned |
| 10 | GPU rendering, advanced media | 2 weeks | Planned |

## Cross-Platform Considerations

### Linux
- Primary development platform
- X11 and Wayland support
- TTY interaction via POSIX APIs

### Windows
- ConPTY (Windows Pseudo Console)
- UTF-16 handling
- GPU via Direct3D

### macOS
- POSIX-based TTY
- Metal GPU support
- Trackpad support

## Development Guidelines

1. **Rust Edition**: 2024 Edition
2. **Code Quality**: Clippy warnings = 0
3. **Architecture**: Clean Architecture, SOLID principles
4. **Testing**: Minimum 80% coverage for core modules
5. **Documentation**: Doc comments on all public APIs
6. **Performance**: Benchmarks for critical paths
