use boa_engine::{
    js_string,
    native_function::NativeFunction,
    object::ObjectInitializer,
    property::Attribute,
    Context, JsArgs, JsResult, JsValue,
};

use aurora_core::EventBus;
use aurora_plugin_sdk::Capability;

/// PluginContextの機能を `aurora` グローバルオブジェクトとしてBoaへ注入する。
/// JS側からは `aurora.notify("title", "body")` のように呼び出せる。
/// Lua版(Phase 6a)と対称的なAPI形状にすることで、プラグイン開発者が
/// 言語を変えても同じメンタルモデルで書けるようにしている(仕様の「Plugin APIを統一」)。
pub fn install_aurora_api(
    ctx: &mut Context,
    plugin_id: String,
    granted: Vec<Capability>,
    event_bus: EventBus,
) {
    // --- notify ---
    let notify_plugin_id = plugin_id.clone();
    let notify_granted = granted.clone();
    let notify_bus = event_bus.clone();
    let notify_fn = NativeFunction::from_copy_closure(move |_this, args, _ctx| {
        if !notify_granted.contains(&Capability::Notification) {
            return Err(boa_engine::JsNativeError::typ()
                .with_message(format!("{notify_plugin_id}: Notification capability not granted"))
                .into());
        }
        let title = args.get_or_undefined(0).to_string(_ctx)?.to_std_string_escaped();
        let body = args.get_or_undefined(1).to_string(_ctx)?.to_std_string_escaped();

        notify_bus.publish(aurora_core::Event::Notification(aurora_core::NotificationPayload {
            title,
            body,
            source_plugin: Some(notify_plugin_id.clone()),
        }));
        Ok(JsValue::undefined())
    });

    // --- publish(topic, json_string) ---
    let publish_plugin_id = plugin_id.clone();
    let publish_bus = event_bus.clone();
    let publish_fn = NativeFunction::from_copy_closure(move |_this, args, _ctx| {
        let topic = args.get_or_undefined(0).to_string(_ctx)?.to_std_string_escaped();
        let json_str = args.get_or_undefined(1).to_string(_ctx)?.to_std_string_escaped();
        let payload: serde_json::Value =
            serde_json::from_str(&json_str).unwrap_or(serde_json::Value::String(json_str));

        publish_bus.publish(aurora_core::Event::Custom {
            source: publish_plugin_id.clone(),
            topic,
            payload,
        });
        Ok(JsValue::undefined())
    });

    // --- log(message) ---
    let log_plugin_id = plugin_id.clone();
    let log_fn = NativeFunction::from_copy_closure(move |_this, args, _ctx| {
        let msg = args.get_or_undefined(0).to_string(_ctx)?.to_std_string_escaped();
        println!("[js:{log_plugin_id}] {msg}");
        Ok(JsValue::undefined())
    });

    let aurora_obj = ObjectInitializer::new(ctx)
        .function(notify_fn, js_string!("notify"), 2)
        .function(publish_fn, js_string!("publish"), 2)
        .function(log_fn, js_string!("log"), 1)
        .build();

    ctx.register_global_property(js_string!("aurora"), aurora_obj, Attribute::all())
        .expect("failed to register aurora global");
}