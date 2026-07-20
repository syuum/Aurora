use libloading::Library;

use aurora_plugin_sdk::{AuroraPlugin, PluginMetadata};

/// ロード済みプラグイン1つぶんの状態。
/// `_lib` を保持し続けることでLibraryがdropされて実体コードが
/// アンロードされてしまう(=`plugin`ポインタがダングリングになる)事故を防ぐ。
/// フィールド順序に注意: Rustは宣言順にdropするため、`plugin`が先に
/// dropされ、その後で`_lib`がdropされる必要がある。
pub struct LoadedPlugin {
    pub plugin: Box<dyn AuroraPlugin>,
    pub metadata: PluginMetadata,
    pub path: std::path::PathBuf,
    _lib: Library,
}

impl LoadedPlugin {
    pub(crate) fn new(plugin: Box<dyn AuroraPlugin>, metadata: PluginMetadata, path: std::path::PathBuf, lib: Library) -> Self {
        Self { plugin, metadata, path, _lib: lib }
    }
}