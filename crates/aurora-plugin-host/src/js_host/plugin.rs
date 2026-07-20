use std::path::{Path, PathBuf};

use boa_engine::{js_string, Context, JsValue, Source};

use aurora_core::{Event, EventBus};
use aurora_plugin_sdk::{Capability, PluginMetadata};

use crate::error::{HostError, Result};
use crate::js_host::bindings::install_aurora_api;
use crate::js_host::sandbox::{create_sandboxed_js, eval_script};

/// JavaScriptで書かれた1プラグインのランタイム状態。
/// Boaの`Context`は`Send`ではないため、Lua版と同様に単一スレッドから
/// 呼び出す前提(PluginManagerのメインループ内でのみ使用)。
pub struct JsPlugin {
    ctx: Context,
    metadata: PluginMetadata,
    path: PathBuf,
}

impl JsPlugin {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let source = std::fs::read_to_string(&path)
            .map_err(|e| HostError::LoadFailed(format!("{}: {e}", path.display())))?;

        let mut ctx = create_sandboxed_js()?;
        eval_script(&mut ctx, &source)?;

        let metadata = Self::extract_metadata(&mut ctx, &path)?;

        Ok(Self { ctx, metadata, path })
    }

    /// JSスクリプトはグローバル `const metadata = { id, name, version }`
    /// を定義する規約(Lua版の`metadata`テーブルと対称)。
    fn extract_metadata(ctx: &mut Context, path: &Path) -> Result<PluginMetadata> {
        let global = ctx.global_object();
        let metadata_val = global
            .get(js_string!("metadata"), ctx)
            .map_err(|_| HostError::LoadFailed(format!("{}: missing global `metadata`", path.display())))?;

        let obj = metadata_val.as_object().ok_or_else(|| {
            HostError::LoadFailed(format!("{}: metadata is not an object", path.display()))
        })?;

        let id = obj
            .get(js_string!("id"), ctx)
            .ok()
            .and_then(|v| v.as_string().map(|s| s.to_std_string_escaped()))
            .ok_or_else(|| HostError::LoadFailed(format!("{}: metadata.id missing", path.display())))?;

        let name = obj
            .get(js_string!("name"), ctx)
            .ok()
            .and_then(|v| v.as_string().map(|s| s.to_std_string_escaped()))
            .unwrap_or_else(|| id.clone());

        let version_str = obj
            .get(js_string!("version"), ctx)
            .ok()
            .and_then(|v| v.as_string().map(|s| s.to_std_string_escaped()))
            .unwrap_or_else(|| "0.1.0".to_string());

        let version = semver::Version::parse(&version_str)
            .map_err(|_| HostError::LoadFailed(format!("{}: invalid version", path.display())))?;

        Ok(PluginMetadata {
            id,
            name,
            version,
            authors: vec![],
            dependencies: vec![],
            capabilities: vec![],
            signature: None,
        })
    }

    pub fn metadata(&self) -> PluginMetadata {
        self.metadata.clone()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn install_api(&mut self, plugin_id: String, granted: Vec<Capability>, event_bus: EventBus) {
        install_aurora_api(&mut self.ctx, plugin_id, granted, event_bus);
    }

    fn call_global_fn(&mut self, name: &str, args: &[JsValue]) -> Result<()> {
        let global = self.ctx.global_object();
        let Ok(func_val) = global.get(js_string!(name), &mut self.ctx) else {
            return Ok(()); // 未定義なら何もしない(フックは任意)
        };
        let Some(func) = func_val.as_object().filter(|o| o.is_callable()) else {
            return Ok(());
        };

        func.call(&JsValue::undefined(), args, &mut self.ctx)
            .map(|_| ())
            .map_err(|e| HostError::LoadFailed(format!("{name}: {e}")))
    }

    pub fn call_on_load(&mut self) -> Result<()> {
        self.call_global_fn("on_load", &[])
    }

    pub fn call_on_event(&mut self, event: &Event) -> Result<()> {
        let json = serde_json::to_string(event).unwrap_or_default();
        let arg = JsValue::from(js_string!(json));
        self.call_global_fn("on_event", &[arg])
    }

    pub fn call_on_unload(&mut self) -> Result<()> {
        self.call_global_fn("on_unload", &[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_temp_js(content: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("aurora_js_test_{}.js", uuid_like()));
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(content.as_bytes()).unwrap();
        path
    }

    fn uuid_like() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64
    }

    #[test]
    fn loads_metadata_from_script() {
        let path = write_temp_js(r#"
            const metadata = { id: "com.test.foo", name: "Foo", version: "1.2.3" };
        "#);
        let plugin = JsPlugin::load(&path).unwrap();
        assert_eq!(plugin.metadata().id, "com.test.foo");
        assert_eq!(plugin.metadata().version.to_string(), "1.2.3");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn missing_metadata_is_error() {
        let path = write_temp_js("let x = 1;");
        assert!(JsPlugin::load(&path).is_err());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn missing_lifecycle_hooks_are_noop() {
        let path = write_temp_js(r#"
            const metadata = { id: "com.test.bar", version: "0.1.0" };
        "#);
        let mut plugin = JsPlugin::load(&path).unwrap();
        // on_load/on_event/on_unload を定義していなくてもエラーにならない
        assert!(plugin.call_on_load().is_ok());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn notify_without_capability_errors() {
        let path = write_temp_js(r#"
            const metadata = { id: "com.test.baz", version: "0.1.0" };
            function on_load() { aurora.notify("t", "b"); }
        "#);
        let mut plugin = JsPlugin::load(&path).unwrap();
        let bus = EventBus::new(4);
        plugin.install_api("com.test.baz".into(), vec![], bus);
        assert!(plugin.call_on_load().is_err());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn notify_with_capability_succeeds() {
        let path = write_temp_js(r#"
            const metadata = { id: "com.test.qux", version: "0.1.0" };
            function on_load() { aurora.notify("t", "b"); }
        "#);
        let mut plugin = JsPlugin::load(&path).unwrap();
        let bus = EventBus::new(4);
        let mut rx = bus.subscribe();
        plugin.install_api("com.test.qux".into(), vec![Capability::Notification], bus);
        plugin.call_on_load().unwrap();

        let received = rx.try_recv().unwrap();
        assert!(matches!(received, Event::Notification(_)));
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn on_event_receives_json_string() {
        let path = write_temp_js(r#"
            const metadata = { id: "com.test.evt", version: "0.1.0" };
            let lastEvent = null;
            function on_event(json) { lastEvent = json; }
        "#);
        let mut plugin = JsPlugin::load(&path).unwrap();
        let result = plugin.call_on_event(&Event::ThemeChanged("dark".into()));
        assert!(result.is_ok());
        std::fs::remove_file(&path).ok();
    }
}