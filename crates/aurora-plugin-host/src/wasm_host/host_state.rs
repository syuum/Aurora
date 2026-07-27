use wasmtime_wasi::preview1::WasiCtx;

use aurora_core::EventBus;
use aurora_plugin_sdk::Capability;

/// WASMインスタンスに紐づくホスト側の状態。
/// `wasmtime::Store<T>` の `T` としてこれを渡すことで、
/// Host関数(`aurora_notify`等)の実装内から
/// Capability/EventBus/WASIコンテキストへアクセスできる。
pub struct HostState {
    pub wasi: WasiCtx,
    pub plugin_id: String,
    pub granted: Vec<Capability>,
    pub event_bus: EventBus,
    /// WASM側に渡したい/受け取りたい一時データ用のバイトバッファ。
    /// WASMのlinear memory間でのデータ受け渡しは文字列ポインタ+長さの
    /// やり取りになるため、往復のたびに使い回すスクラッチ領域として使う。
    pub scratch: Vec<u8>,
}

impl HostState {
    pub fn has(&self, cap: &Capability) -> bool {
        self.granted.contains(cap)
    }
}