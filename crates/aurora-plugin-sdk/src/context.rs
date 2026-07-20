use aurora_core::{Event, EventBus, Result};

use crate::capability::Capability;

/// Pluginが実行時に受け取るAPIの束。
/// 各サブAPIはCapabilityチェック済みの状態でのみ生成される
/// (Hostが「宣言された権限に応じたContext」を組み立てて渡す)。
pub struct PluginContext {
    pub granted_capabilities: Vec<Capability>,
    pub event_bus: EventBus,
    pub plugin_id: String,
}

impl PluginContext {
    pub fn has(&self, cap: &Capability) -> bool {
        self.granted_capabilities.contains(cap)
    }

    /// Capability確認込みのイベント発行。
    /// Custom eventのsourceに自動でplugin_idを刻むことで、
    /// EventBus購読者側が「どのプラグイン由来か」を必ず判別できるようにする。
    pub fn publish(&self, topic: &str, payload: serde_json::Value) {
        self.event_bus.publish(Event::Custom {
            source: self.plugin_id.clone(),
            topic: topic.to_string(),
            payload,
        });
    }

    pub fn notify(&self, title: &str, body: &str) -> Result<()> {
        if !self.has(&Capability::Notification) {
            return Err(aurora_core::AuroraError::PermissionDenied(format!(
                "{} lacks Notification capability", self.plugin_id
            )));
        }
        self.event_bus.publish(Event::Notification(aurora_core::NotificationPayload {
            title: title.to_string(),
            body: body.to_string(),
            source_plugin: Some(self.plugin_id.clone()),
        }));
        Ok(())
    }
}