use wasmtime::{Caller, Linker};

use aurora_core::NotificationPayload;
use aurora_plugin_sdk::Capability;

use super::host_state::HostState;

/// WASM側から呼び出せるHost関数(import)群を`Linker`に登録する。
/// WASM(C ABI相当)とのやり取りはポインタ+長さのペアで文字列を受け渡す方式
/// (WITやComponent Modelを使えばより型安全にできるが、まずcore wasmで
/// 最小実装する: 将来の拡張ポイント参照)。
pub fn register_host_functions(linker: &mut Linker<HostState>) -> Result<(), wasmtime::Error> {
    // aurora_notify(title_ptr, title_len, body_ptr, body_len) -> i32 (0=success, 1=denied)
    linker.func_wrap(
        "aurora",
        "notify",
        |mut caller: Caller<'_, HostState>, title_ptr: i32, title_len: i32, body_ptr: i32, body_len: i32| -> i32 {
            let title = match read_wasm_string(&mut caller, title_ptr, title_len) {
                Ok(s) => s,
                Err(_) => return 1,
            };
            let body = match read_wasm_string(&mut caller, body_ptr, body_len) {
                Ok(s) => s,
                Err(_) => return 1,
            };

            let state = caller.data();
            if !state.has(&Capability::Notification) {
                return 1;
            }

            let plugin_id = state.plugin_id.clone();
            state.event_bus.publish(aurora_core::Event::Notification(NotificationPayload {
                title,
                body,
                source_plugin: Some(plugin_id),
            }));
            0
        },
    )?;

    // aurora_publish(topic_ptr, topic_len, payload_ptr, payload_len) -> i32
    linker.func_wrap(
        "aurora",
        "publish",
        |mut caller: Caller<'_, HostState>, topic_ptr: i32, topic_len: i32, payload_ptr: i32, payload_len: i32| -> i32 {
            let topic = match read_wasm_string(&mut caller, topic_ptr, topic_len) {
                Ok(s) => s,
                Err(_) => return 1,
            };
            let payload_str = match read_wasm_string(&mut caller, payload_ptr, payload_len) {
                Ok(s) => s,
                Err(_) => return 1,
            };
            let payload: serde_json::Value =
                serde_json::from_str(&payload_str).unwrap_or(serde_json::Value::String(payload_str));

            let state = caller.data();
            let plugin_id = state.plugin_id.clone();
            state.event_bus.publish(aurora_core::Event::Custom {
                source: plugin_id,
                topic,
                payload,
            });
            0
        },
    )?;

    // aurora_log(msg_ptr, msg_len)
    linker.func_wrap(
        "aurora",
        "log",
        |mut caller: Caller<'_, HostState>, msg_ptr: i32, msg_len: i32| {
            if let Ok(msg) = read_wasm_string(&mut caller, msg_ptr, msg_len) {
                let plugin_id = caller.data().plugin_id.clone();
                println!("[wasm:{plugin_id}] {msg}");
            }
        },
    )?;

    Ok(())
}

/// WASMのlinear memoryから文字列を読み出すヘルパー。
/// メモリエクスポート名は規約として `memory` を要求する
/// (wasm-bindgen/wit-bindgen等の標準的な出力に合わせている)。
fn read_wasm_string(
    caller: &mut Caller<'_, HostState>,
    ptr: i32,
    len: i32,
) -> Result<String, ()> {
    let memory = caller
        .get_export("memory")
        .and_then(|e| e.into_memory())
        .ok_or(())?;

    if ptr < 0 || len < 0 {
        return Err(());
    }

    let data = memory.data(caller);
    let start = ptr as usize;
    let end = start + len as usize;
    let bytes = data.get(start..end).ok_or(())?;

    String::from_utf8(bytes.to_vec()).map_err(|_| ())
}