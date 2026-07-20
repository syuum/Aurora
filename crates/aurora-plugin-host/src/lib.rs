pub mod error;
pub mod loaded;
pub mod loader;
pub mod dependency;
pub mod manager;
pub mod watcher;
pub mod lua_host; // 追加

pub use error::{HostError, Result};
pub use manager::{PermissionPolicy, PluginManager};
pub use watcher::HotReloadWatcher;
pub use lua_host::LuaPlugin;