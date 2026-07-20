use std::collections::HashMap;
use std::path::PathBuf;

use aurora_core::{Event, EventBus};
use aurora_plugin_sdk::{Capability, PluginContext};

use crate::dependency::{topological_order, validate_dependencies};
use crate::error::{HostError, Result};
use crate::loaded::LoadedPlugin;
use crate::loader::load_from_path;

/// Capability許可のポリシー。実際にはインストール時にユーザーが承認した
/// 内容をここへ保存する(Marketplace実装時に永続化層と接続する)。
pub struct PermissionPolicy {
    granted: HashMap<String, Vec<Capability>>,
}

impl PermissionPolicy {
    pub fn new() -> Self {
        Self { granted: HashMap::new() }
    }

    pub fn grant(&mut self, plugin_id: &str, caps: Vec<Capability>) {
        self.granted.insert(plugin_id.to_string(), caps);
    }

    pub fn granted_for(&self, plugin_id: &str) -> Vec<Capability> {
        self.granted.get(plugin_id).cloned().unwrap_or_default()
    }
}

/// プラグイン全体のライフサイクル管理(ロード・依存解決・ホットリロード)。
pub struct PluginManager {
    plugins: HashMap<String, LoadedPlugin>,
    policy: PermissionPolicy,
    event_bus: EventBus,
}

impl PluginManager {
    pub fn new(event_bus: EventBus) -> Self {
        Self { plugins: HashMap::new(), policy: PermissionPolicy::new(), event_bus }
    }

    pub fn policy_mut(&mut self) -> &mut PermissionPolicy {
        &mut self.policy
    }

    /// 指定ディレクトリ以下の複数プラグインを、依存関係の解決順にロードする。
    pub fn load_all(&mut self, paths: Vec<PathBuf>) -> Result<()> {
        let mut loaded_raw: Vec<LoadedPlugin> = Vec::new();
        for path in paths {
            loaded_raw.push(load_from_path(&path)?);
        }

        let metas: Vec<_> = loaded_raw.iter().map(|p| p.metadata.clone()).collect();
        validate_dependencies(&metas)?;
        let order = topological_order(&metas);

        // ロード順序どおりに並べ替えてon_loadを呼ぶ
        let mut by_id: HashMap<String, LoadedPlugin> =
            loaded_raw.into_iter().map(|p| (p.metadata.id.clone(), p)).collect();

        for id in order {
            if let Some(mut plugin) = by_id.remove(&id) {
                self.call_on_load(&mut plugin)?;
                self.plugins.insert(id, plugin);
            }
        }
        Ok(())
    }

    fn call_on_load(&self, loaded: &mut LoadedPlugin) -> Result<()> {
        let granted = self.policy.granted_for(&loaded.metadata.id);
        let mut ctx = PluginContext {
            granted_capabilities: granted,
            event_bus: self.event_bus.clone(),
            plugin_id: loaded.metadata.id.clone(),
        };
        loaded.plugin.on_load(&mut ctx).map_err(HostError::Core)
    }

    /// 指定プラグインのみをアンロード→再ロードする(ホットリロード)。
    /// パス・Capabilityは以前のものを引き継ぐ。
    pub fn reload(&mut self, plugin_id: &str) -> Result<()> {
        let Some(old) = self.plugins.remove(plugin_id) else {
            return Err(HostError::LoadFailed(format!("plugin not loaded: {plugin_id}")));
        };
        let path = old.path.clone();

        // 明示的にdropしてOS上のライブラリハンドルを解放(Linux/macOSでは
        // 同名ファイル書き換え後の再mmapに必要。Windowsは実行中dllを
        // 削除できない制約があるため、実運用では一時ファイル名にリネームして
        // ロードする方式を別途検討する: 改善案参照)。
        self.unload_internal(old)?;

        let mut new_plugin = load_from_path(&path)?;
        self.call_on_load(&mut new_plugin)?;
        self.plugins.insert(plugin_id.to_string(), new_plugin);

        self.event_bus.publish(Event::Custom {
            source: "aurora.plugin_host".into(),
            topic: "plugin_reloaded".into(),
            payload: serde_json::json!({ "plugin_id": plugin_id }),
        });
        Ok(())
    }

    pub fn unload(&mut self, plugin_id: &str) -> Result<()> {
        if let Some(loaded) = self.plugins.remove(plugin_id) {
            self.unload_internal(loaded)?;
        }
        Ok(())
    }

    fn unload_internal(&self, mut loaded: LoadedPlugin) -> Result<()> {
        let granted = self.policy.granted_for(&loaded.metadata.id);
        let mut ctx = PluginContext {
            granted_capabilities: granted,
            event_bus: self.event_bus.clone(),
            plugin_id: loaded.metadata.id.clone(),
        };
        loaded.plugin.on_unload(&mut ctx).map_err(HostError::Core)
        // loadedがここでdrop -> plugin(Box) -> _lib(Library) の順にdropされる
    }

    /// 全プラグインへイベントをブロードキャストする(Shell側のメインループから
    /// EventBus購読経由で呼ばれる想定、あるいは直接dispatchするラッパー)。
    pub fn dispatch(&mut self, event: &Event) -> Result<()> {
        for (id, loaded) in self.plugins.iter_mut() {
            let granted = self.policy.granted_for(id);
            let mut ctx = PluginContext {
                granted_capabilities: granted,
                event_bus: self.event_bus.clone(),
                plugin_id: id.clone(),
            };
            loaded.plugin.on_event(event, &mut ctx).map_err(HostError::Core)?;
        }
        Ok(())
    }

    pub fn loaded_ids(&self) -> Vec<String> {
        self.plugins.keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_policy_grants_and_retrieves() {
        let mut policy = PermissionPolicy::new();
        policy.grant("com.aurora.test", vec![Capability::Notification]);
        assert_eq!(policy.granted_for("com.aurora.test"), vec![Capability::Notification]);
    }

    #[test]
    fn ungranted_plugin_has_no_capabilities() {
        let policy = PermissionPolicy::new();
        assert!(policy.granted_for("com.aurora.unknown").is_empty());
    }
}