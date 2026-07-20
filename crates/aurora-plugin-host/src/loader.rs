use std::path::Path;

use libloading::{Library, Symbol};

use aurora_plugin_sdk::{PluginCreateFn, PLUGIN_CREATE_SYMBOL};

use crate::error::{HostError, Result};
use crate::loaded::LoadedPlugin;

/// cdylib(.so/.dll/.dylib)からプラグインを1つ生成する。
/// # Safety
/// 呼び出すプラグインバイナリが `PluginCreateFn` シグネチャを
/// 正しく実装していることを前提とする(現状はcdylib配布時の規約でのみ保証、
/// Marketplace側で署名検証済みのバイナリのみ許可することでリスクを緩和する)。
pub fn load_from_path(path: impl AsRef<Path>) -> Result<LoadedPlugin> {
    let path = path.as_ref();

    let lib = unsafe {
        Library::new(path).map_err(|e| HostError::LoadFailed(format!("{}: {e}", path.display())))?
    };

    let create_fn: Symbol<PluginCreateFn> = unsafe {
        lib.get(PLUGIN_CREATE_SYMBOL)
            .map_err(|_| HostError::SymbolNotFound(String::from_utf8_lossy(PLUGIN_CREATE_SYMBOL).to_string()))?
    };

    let raw_ptr = unsafe { create_fn() };
    let plugin = unsafe { Box::from_raw(raw_ptr) };
    let metadata = plugin.metadata();

    Ok(LoadedPlugin::new(plugin, metadata, path.to_path_buf(), lib))
}