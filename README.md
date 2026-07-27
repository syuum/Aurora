# Aurora TDE - Terminal Desktop Environment

Aurora is a terminal desktop environment written in Rust: multi-window
management, a plugin system (Rust / Lua / JavaScript / WASM), a theme engine,
and a set of built-in apps (explorer, dashboard, media player, markdown
viewer, editor), all running inside a terminal.

> **Status: early / work in progress.** Several crates below are functional
> (`aurora-core`, `aurora-media`, `aurora-marketplace`, `aurora-plugin-host`),
> while others (`aurora-shell`, `xtask`, and most of the app-level crates) are
> still scaffolding — see [Current status](#current-status) for specifics
> before assuming a feature works end-to-end.

## Requirements

- **Rust**: a recent stable toolchain supporting the 2024 edition
  (`rustup update stable`). Install via [rustup.rs](https://rustup.rs) if you
  don't already have it.
- **A C compiler / linker** (`cc`, or MSVC Build Tools on Windows): needed to
  build vendored native dependencies (`mlua` with the `vendored` Lua build,
  `rusqlite` with `bundled` SQLite, `git2`).
- **SDL2 development libraries**: `sdl2` is a direct dependency without the
  `bundled` feature, so the system SDL2 dev package must be installed and
  discoverable by `pkg-config` / the linker.
- **Audio dev libraries for `cpal`** (Linux only): ALSA development headers.
  macOS/Windows use the native CoreAudio/WASAPI backends and need nothing
  extra.

### Per-platform setup

**Linux (Debian/Ubuntu)**

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libsdl2-dev libasound2-dev
```

**Linux (Fedora)**

```bash
sudo dnf install -y gcc pkg-config SDL2-devel alsa-lib-devel
```

**macOS**

```bash
xcode-select --install
brew install sdl2 pkg-config
```

**Windows**

- Install the MSVC Build Tools (or the full Visual Studio) for the C/C++
  toolchain.
- Install SDL2 (e.g. via [vcpkg](https://github.com/microsoft/vcpkg):
  `vcpkg install sdl2`) and make sure `SDL2.dll` / the SDL2 `lib`/`include`
  paths are on `LIB`/`INCLUDE`, or set `SDL2_LIB_DIR` if you're using a
  prebuilt SDL2 devel archive.

## Getting the code

```bash
git clone <this-repository-url>
cd Aurora
```

## Building

```bash
# Debug build (fast to compile, slower to run)
cargo build --workspace

# Release build (slower to compile, optimized)
cargo build --workspace --release
```

This is a Cargo workspace (`resolver = "2"`) with all crates under
`crates/*` plus `xtask`; `cargo build --workspace` builds everything in one
pass.

## Running

The CLI (plugin marketplace management) is the crate with real, working
subcommands today:

```bash
# via cargo, from the workspace root
cargo run --bin aurora -- search "some-plugin"
cargo run --bin aurora -- install <plugin-id>
cargo run --bin aurora -- list --detailed
cargo run --bin aurora -- remove <plugin-id>
cargo run --bin aurora -- publish <manifest-path> --token <token> [--dry-run]

# or, after a release build
./target/release/aurora --help
```

`aurora-shell` (the terminal desktop shell itself) and `xtask` (intended for
project automation) currently only print `Hello, world!` — there is no
window manager / renderer loop to run yet.

## Testing

```bash
# Whole workspace
cargo test --workspace

# A single crate
cargo test -p aurora-core

# With output
cargo test --workspace -- --nocapture
```

## Project structure

```
Aurora/
├── Cargo.toml                  # Workspace root — shared dependency versions
├── Cargo.lock
├── ARCHITECTURE.md             # System design notes
├── xtask/                      # Project automation (stub)
└── crates/
    ├── aurora-core/            # Shared types, error handling, event bus
    ├── aurora-renderer/        # Terminal rendering
    ├── aurora-wm/              # Window manager
    ├── aurora-terminal/        # Terminal emulator (PTY)
    ├── aurora-plugin-sdk/      # Types shared with plugin authors
    ├── aurora-plugin-host/     # Plugin runtime host (Rust/Lua/JS/WASM)
    ├── aurora-marketplace/     # Plugin registry, search, download, publish
    ├── aurora-media/           # Image/video/audio processing, thumbnails
    ├── aurora-theme/           # Theme engine
    ├── aurora-workspace/       # Workspace layout persistence
    ├── aurora-security/        # Signing / permission primitives
    ├── aurora-network/         # Networking helpers
    ├── aurora-sync/            # SSH/remote sync
    ├── aurora-ipc/             # Inter-process communication
    ├── aurora-notification/    # Notification system
    ├── aurora-settings/        # Configuration
    ├── aurora-explorer/        # File explorer app
    ├── aurora-dashboard/       # Dashboard app
    ├── aurora-markdown/        # Markdown viewer app
    ├── aurora-editor/          # Text editor app
    ├── aurora-browser/         # In-terminal browser app
    ├── aurora-lsp/             # Language server integration
    ├── aurora-gpu/             # GPU rendering backend
    ├── aurora-remote/          # Remote workspace features
    ├── aurora-performance/     # Perf profiling helpers
    ├── aurora-cli/             # `aurora` binary — plugin marketplace CLI
    └── aurora-shell/           # `aurora-shell` binary — TDE entry point (stub)
```

## Current status

Roughly, in order of how usable each area is today:

- **Working**: `aurora-core` (error types, event bus), `aurora-media`
  (image load/resize/rotate/crop + PNG thumbnail generation via the `image`
  crate), `aurora-marketplace` (registry/search/download/cache/publish),
  `aurora-plugin-host` (WASM plugin loading on `wasmtime` with fuel-limited
  execution and capability gating), `aurora-cli` (the `aurora` binary's
  subcommands).
- **Stubbed / not yet implemented**: `aurora-shell` (no shell loop yet),
  `xtask` (no automation yet), video thumbnail extraction in
  `aurora-media` (frame extraction from video is a TODO — see the comment in
  `crates/aurora-media/src/thumbnail.rs`), and most of the app-level crates
  (`aurora-explorer`, `aurora-dashboard`, `aurora-markdown`, `aurora-editor`,
  `aurora-browser`) which are early scaffolding per `ARCHITECTURE.md`'s
  phased roadmap (see that file for the full phase breakdown).

### Notable recent fixes

- Removed unused `thumbnailer` and `ffmpeg-sys-next` dependencies from
  `aurora-media` — they weren't referenced anywhere in the code but were
  pulling in an incompatible old `image` version and, in `ffmpeg-sys-next`'s
  case, requiring system FFmpeg dev libraries just to build.
- Implemented `aurora-marketplace`'s `Downloader` type (was previously an
  unresolved import — the file only contained a duplicate of `Repository`).
- Updated `aurora-plugin-host`'s WASI integration from the removed
  `wasmtime_wasi::preview1` / `wasmtime_wasi::sync` module paths to the
  current `wasmtime_wasi::p1` API (`WasiCtxBuilder::build_p1()` +
  `p1::add_to_linker_sync`), matching the `wasmtime-wasi` version pinned in
  the workspace.

## Troubleshooting

**"error: linker `cc` not found"**
Install the platform build tools listed under [Requirements](#requirements)
(`build-essential` on Debian/Ubuntu, Xcode Command Line Tools on macOS, MSVC
Build Tools on Windows).

**SDL2-related linker errors**
Confirm SDL2 dev libraries are installed and discoverable — on Linux,
`pkg-config --libs sdl2` should print flags rather than an error; on Windows,
double-check `LIB`/`INCLUDE` (or `SDL2_LIB_DIR`) point at the SDL2 devel
archive you downloaded.

**Multiple versions of a crate in the dependency graph**
If you see a "mismatched types ... there are multiple different versions of
crate X" error, run `cargo tree -i <crate-name>` to see which dependency is
pulling in the conflicting version, then either bump/pin it in the relevant
crate's `Cargo.toml`, or use a `[patch.crates-io]` entry in the workspace
root `Cargo.toml` to force a single version.

## License

The workspace declares `license = "MIT"` in `Cargo.toml`, but no `LICENSE`
file is committed yet — add one before treating this as truly MIT-licensed
for external use.
