pub mod capability;
pub mod context;
pub mod metadata;
pub mod plugin;

pub use capability::{Capability, NetworkScope, PathScope};
pub use context::PluginContext;
pub use metadata::{PluginDependency, PluginMetadata};
pub use plugin::{AuroraPlugin, PluginCreateFn, PLUGIN_CREATE_SYMBOL};