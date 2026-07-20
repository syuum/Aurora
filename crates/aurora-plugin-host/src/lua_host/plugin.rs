use std::path::{Path, PathBuf};

use mlua::Lua;

use aurora_core::{Event, EventBus};
use aurora_plugin_sdk::{Capability, PluginMetadata};

use crate::error::{HostError, Result};
use crate::lua_host::bindings::{get_global_fn, install_aurora_api, LUA_ON_EVENT, LUA_ON_LOAD, LUA_ON_UNLOAD};
use crate::lua_host::sandbox::create_sandboxed_lua;

/// Luaで書かれた1プラグインのランタイム状態。
/// `Lua`インスタンス自体は`Send`だが`Sync`ではないため、
/// PluginManagerが単一スレッドから呼び出す前提(改善案参照)。
pub struct LuaPlugin {
    lua: Lua,
    metadata: PluginMetadata,
    path: PathBuf,
}

impl LuaPlugin {
    /// .luaファイルを読み込み、メタデータテーブル(グローバル`metadata`)を
    /// 抽出してから、まだAPI注入・on_loadは呼ばない状態で返す。
    /// 実際のAPI注入はPluginManager側がCapability確定後に`install_api`で行う。
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let source = std::fs::read_to_string(&path)
            .map_err(|e| HostError::LoadFailed(format!("{}: {e}", path.display())))?;

        let lua = create_sandboxed_lua()?;
        lua.load(&source)
            .exec()
            .map_err(|e| HostError::LoadFailed(format!("lua exec failed: {e}")))?;

        let metadata = Self::extract_metadata(&lua, &path)?;

        Ok(Self { lua, metadata, path })
    }

    /// Luaスクリプトはグローバルテーブル `metadata = { id=..., version=..., ... }`
    /// を定義する規約とする(Rust cdylibのPluginMetadata構造と対称)。
    fn extract_metadata(lua: &Lua, path: &Path) -> Result<PluginMetadata> {
        let table: mlua::Table = lua.globals().get("metadata").map_err(|_| {
            HostError::LoadFailed(format!("{}: missing global `metadata` table", path.display()))
        })?;

        let id: String = table.get("id").map_err(|_| {
            HostError::LoadFailed(format!("{}: metadata.id missing", path.display()))
        })?;
        let name: String = table.get("name").unwrap_or_else(|_| id.clone());
        let version_str: String = table.get("version").unwrap_or_else(|_| "0.1.0".into());
        let version = semver::Version::parse(&version_str)
            .map_err(|_| HostError::LoadFailed(format!("{}: invalid version", path.display())))?;

        Ok(PluginMetadata {
            id,
            name,
            version,
            authors: vec![],
            dependencies: vec![], // Lua簡易プラグインは依存解決の対象外(まず単体動作を優先)
            capabilities: vec![], // Marketplace/manifestファイル側で別途宣言する想定(改善案参照)
            signature: None,
        })
    }

    pub fn metadata(&self) -> PluginMetadata {
        self.metadata.clone()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn install_api(&self, plugin_id: String, granted: Vec<Capability>, event_bus: EventBus) -> Result<()> {
        install_aurora_api(&self.lua, plugin_id, granted, event_bus)
            .map_err(|e: mlua::Error| HostError::LoadFailed(e.to_string()))
    }

    pub fn call_on_load(&self) -> Result<()> {
        if let Some(f) = get_global_fn(&self.lua, LUA_ON_LOAD) {
            f.call::<()>(()).map_err(|e| HostError::LoadFailed(format!("on_load: {e}")))?; // `<()>` に修正
        }
        Ok(())
    }

    pub fn call_on_event(&self, event: &Event) -> Result<()> {
        if let Some(f) = get_global_fn(&self.lua, LUA_ON_EVENT) {
            let json = serde_json::to_string(event).unwrap_or_default();
            f.call::<()>(json).map_err(|e| HostError::LoadFailed(format!("on_event: {e}")))?; // `<()>` に修正
        }
        Ok(())
    }

    pub fn call_on_unload(&self) -> Result<()> {
        if let Some(f) = get_global_fn(&self.lua, LUA_ON_UNLOAD) {
            f.call::<()>(()).map_err(|e| HostError::LoadFailed(format!("on_unload: {e}")))?; // `<()>` に修正
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_temp_lua(content: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("aurora_lua_test_{}.lua", uuid_like()));
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(content.as_bytes()).unwrap();
        path
    }

    fn uuid_like() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64
    }

    #[test]
    fn loads_metadata_from_script() {
        let path = write_temp_lua(r#"
            metadata = { id = "com.test.foo", name = "Foo", version = "1.2.3" }
        "#);
        let plugin = LuaPlugin::load(&path).unwrap();
        assert_eq!(plugin.metadata().id, "com.test.foo");
        assert_eq!(plugin.metadata().version.to_string(), "1.2.3");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn missing_metadata_table_is_error() {
        let path = write_temp_lua("x = 1");
        assert!(LuaPlugin::load(&path).is_err());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn calls_lifecycle_hooks_without_api_installed() {
        let path = write_temp_lua(r#"
            metadata = { id = "com.test.bar", version = "0.1.0" }
            loaded = false
            function on_load() loaded = true end
        "#);
        let plugin = LuaPlugin::load(&path).unwrap();
        plugin.call_on_load().unwrap();
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn notify_without_capability_errors() {
        let path = write_temp_lua(r#"
            metadata = { id = "com.test.baz", version = "0.1.0" }
            function on_load() aurora.notify("t", "b") end
        "#);
        let plugin = LuaPlugin::load(&path).unwrap();
        let bus = EventBus::new(4);
        plugin.install_api("com.test.baz".into(), vec![], bus).unwrap();
        // Notification capability未付与なので on_load 内の notify がエラーになるはず
        assert!(plugin.call_on_load().is_err());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn notify_with_capability_succeeds() {
        let path = write_temp_lua(r#"
            metadata = { id = "com.test.qux", version = "0.1.0" }
            function on_load() aurora.notify("t", "b") end
        "#);
        let plugin = LuaPlugin::load(&path).unwrap();
        let bus = EventBus::new(4);
        let mut rx = bus.subscribe();
        plugin.install_api("com.test.qux".into(), vec![Capability::Notification], bus).unwrap();
        plugin.call_on_load().unwrap();

        let received = rx.try_recv().unwrap();
        assert!(matches!(received, Event::Notification(_)));
        std::fs::remove_file(&path).ok();
    }
}