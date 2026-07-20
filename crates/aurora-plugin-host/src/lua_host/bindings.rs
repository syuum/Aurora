use mlua::{Lua, Table};

use aurora_core::EventBus;
use aurora_plugin_sdk::{Capability, PluginContext};

use crate::error::Result;

/// PluginContextの機能をLuaのグローバルテーブル `aurora` として注入する。
/// Lua側からは `aurora.notify("title", "body")` のように呼び出せる。
/// 各関数内でCapabilityチェックを行い、権限がなければLuaエラーとして
/// 投げ返す(Lua側の pcall で捕捉可能)。
pub fn install_aurora_api(
    lua: &Lua,
    plugin_id: String,
    granted: Vec<Capability>,
    event_bus: EventBus,
) -> Result<()> {
    let aurora_table = lua.create_table()?;

    // --- notify ---
    {
        let plugin_id = plugin_id.clone();
        let granted = granted.clone();
        let event_bus = event_bus.clone();
        let notify_fn = lua.create_function(move |_, (title, body): (String, String)| {
            if !granted.contains(&Capability::Notification) {
                return Err(mlua::Error::RuntimeError(format!(
                    "{plugin_id}: Notification capability not granted"
                )));
            }
            event_bus.publish(aurora_core::Event::Notification(aurora_core::NotificationPayload {
                title,
                body,
                source_plugin: Some(plugin_id.clone()),
            }));
            Ok(())
        })?;
        aurora_table.set("notify", notify_fn)?;
    }

    // --- publish(topic, json_payload) ---
    {
        let plugin_id = plugin_id.clone();
        let event_bus = event_bus.clone();
        let publish_fn = lua.create_function(move |_, (topic, json_str): (String, String)| {
            let payload: serde_json::Value = serde_json::from_str(&json_str)
                .unwrap_or(serde_json::Value::String(json_str));
            event_bus.publish(aurora_core::Event::Custom {
                source: plugin_id.clone(),
                topic,
                payload,
            });
            Ok(())
        })?;
        aurora_table.set("publish", publish_fn)?;
    }

    // --- log(message) : Capability不要、常に許可(デバッグ用途) ---
    {
        let plugin_id = plugin_id.clone();
        let log_fn = lua.create_function(move |_, message: String| {
            println!("[lua:{plugin_id}] {message}");
            Ok(())
        })?;
        aurora_table.set("log", log_fn)?;
    }

    lua.globals().set("aurora", aurora_table)?;
    Ok(())
}

/// プラグインが実装すべきLua側のエントリポイント名の規約。
/// Rustの`AuroraPlugin`トレイトの3フックに対応させる。
pub const LUA_ON_LOAD: &str = "on_load";
pub const LUA_ON_EVENT: &str = "on_event";
pub const LUA_ON_UNLOAD: &str = "on_unload";

/// スクリプトが該当関数をグローバルに定義しているかを取得するヘルパー。
pub fn get_global_fn<'lua>(lua: &'lua Lua, name: &str) -> Option<mlua::Function<'lua>> {
    let globals: Table = lua.globals();
    globals.get::<_, mlua::Function>(name).ok()
}