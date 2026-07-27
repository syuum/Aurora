use std::path::{Path, PathBuf};

use wasmtime::{Engine, Instance, Linker, Module, Store};
use wasmtime_wasi::preview1::{WasiCtx, WasiCtxBuilder};

use aurora_core::{Event, EventBus};
use aurora_plugin_sdk::{Capability, PluginMetadata};

use crate::error::{HostError, Result};
use crate::wasm_host::bindings::register_host_functions;
use crate::wasm_host::host_state::HostState;
use crate::wasm_host::sandbox::{DEFAULT_FUEL, create_engine};

/// WASMで書かれた1プラグインのランタイム状態。
/// `Store<HostState>`が実行ごとの状態(WASI, Capability, EventBus)を保持し、
/// `Instance`はモジュールの関数呼び出しに使う。
pub struct WasmPlugin {
    store: Store<HostState>,
    instance: Instance,
    metadata: PluginMetadata,
    path: PathBuf,
}

impl WasmPlugin {
    /// WASMモジュールをロードする。この時点ではCapabilityはまだ確定していないため
    /// 空のグラント状態でインスタンス化し、`install_api`相当の権限付与は
    /// 実際には`HostState`をStore生成時に渡す一度きりの設計にしている
    /// (Lua/JS版と異なり、WASMは「後から動的にAPIを差し替える」ことができないため)。
    pub fn load(
        path: impl AsRef<Path>,
        plugin_id: String,
        granted: Vec<Capability>,
        event_bus: EventBus,
    ) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let engine = create_engine()?;

        let module = Module::from_file(&engine, &path)
            .map_err(|e| HostError::LoadFailed(format!("{}: {e}", path.display())))?;

        let wasi = WasiCtxBuilder::new()
            // Capabilityで許可されていない限り、標準入出力すら与えない
            // (最も厳格な既定値からスタートし、必要な分だけ緩める設計)
            .build();

        let host_state = HostState {
            wasi,
            plugin_id: plugin_id.clone(),
            granted,
            event_bus,
            scratch: Vec::new(),
        };

        let mut store = Store::new(&engine, host_state);
        store
            .set_fuel(DEFAULT_FUEL)
            .map_err(|e| HostError::LoadFailed(format!("set_fuel failed: {e}")))?;

        let mut linker: Linker<HostState> = Linker::new(&engine);
        
        // `sync::add_to_linker` から `preview1::add_to_linker_sync` に修正します
        wasmtime_wasi::preview1::add_to_linker_sync(&mut linker, |s: &mut HostState| &mut s.wasi)
            .map_err(|e| HostError::LoadFailed(format!("wasi linker failed: {e}")))?;
        register_host_functions(&mut linker)
            .map_err(|e| HostError::LoadFailed(format!("host fn registration failed: {e}")))?;

        let instance = linker
            .instantiate(&mut store, &module)
            .map_err(|e| HostError::LoadFailed(format!("instantiate failed: {e}")))?;

        let metadata = Self::extract_metadata(&mut store, &instance, &path, plugin_id)?;

        Ok(Self {
            store,
            instance,
            metadata,
            path,
        })
    }

    /// WASMモジュールは規約として `aurora_metadata_version` (i32 export, 例: 010200 = 1.2.0)
    /// のようなシンプルなexportを持つものとする。
    /// 完全なJSON metadataの読み出しはComponent Model移行後の課題とし、
    /// core wasmの現段階ではビルド時に別途渡された`plugin_id`と、
    /// モジュールが公開する最小限のバージョン情報のみで構成する(改善案参照)。
    fn extract_metadata(
        store: &mut Store<HostState>,
        instance: &Instance,
        path: &Path,
        plugin_id: String,
    ) -> Result<PluginMetadata> {
        let version = instance
            .get_typed_func::<(), i32>(&mut *store, "aurora_metadata_version")
            .ok()
            .and_then(|f| f.call(&mut *store, ()).ok())
            .map(decode_version)
            .unwrap_or_else(|| "0.1.0".to_string());

        let version = semver::Version::parse(&version).map_err(|_| {
            HostError::LoadFailed(format!("{}: invalid version export", path.display()))
        })?;

        Ok(PluginMetadata {
            id: plugin_id.clone(),
            name: plugin_id,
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

    /// Fuelを使い切っていた場合(前回実行でトラップした場合)に補充する。
    /// 呼び出しごとに一定量を再供給することで、1回のイベント処理あたりの
    /// 実行量に上限を設ける(仕様の安全性要件に対応)。
    fn refuel(&mut self) -> Result<()> {
        self.store
            .set_fuel(DEFAULT_FUEL)
            .map_err(|e| HostError::LoadFailed(format!("refuel failed: {e}")))
    }

    fn call_export_no_args(&mut self, name: &str) -> Result<()> {
        self.refuel()?;
        let Ok(func) = self
            .instance
            .get_typed_func::<(), ()>(&mut self.store, name)
        else {
            return Ok(()); // export未定義なら何もしない(フックは任意)
        };
        func.call(&mut self.store, ()).map_err(|e| {
            HostError::LoadFailed(format!("{name} trapped (fuel exhausted or panic): {e}"))
        })
    }

    pub fn call_on_load(&mut self) -> Result<()> {
        self.call_export_no_args("on_load")
    }

    /// on_eventはWASM側のlinear memoryへJSON文字列を書き込む必要があるため、
    /// 簡易実装として「Guest側がexportする `alloc(len) -> ptr` を呼んで
    /// 書き込み先を確保してもらう」という、wasm-bindgen等でも一般的な
    /// パターンを採用する。
    pub fn call_on_event(&mut self, event: &Event) -> Result<()> {
        self.refuel()?;
        let json = serde_json::to_string(event).unwrap_or_default();
        let bytes = json.as_bytes();

        let Ok(alloc) = self
            .instance
            .get_typed_func::<i32, i32>(&mut self.store, "alloc")
        else {
            return Ok(()); // Guestがalloc/on_eventを実装していない場合はスキップ
        };
        let Ok(on_event) = self
            .instance
            .get_typed_func::<(i32, i32), ()>(&mut self.store, "on_event")
        else {
            return Ok(());
        };

        let ptr = alloc
            .call(&mut self.store, bytes.len() as i32)
            .map_err(|e| HostError::LoadFailed(format!("alloc trapped: {e}")))?;

        let memory = self
            .instance
            .get_memory(&mut self.store, "memory")
            .ok_or_else(|| HostError::LoadFailed("no exported memory".into()))?;
        memory
            .write(&mut self.store, ptr as usize, bytes)
            .map_err(|e| HostError::LoadFailed(format!("memory write failed: {e}")))?;

        on_event
            .call(&mut self.store, (ptr, bytes.len() as i32))
            .map_err(|e| HostError::LoadFailed(format!("on_event trapped: {e}")))
    }

    pub fn call_on_unload(&mut self) -> Result<()> {
        self.call_export_no_args("on_unload")
    }
}

fn decode_version(packed: i32) -> String {
    // 例: 010200 -> "1.2.0" という単純なpacked-decimal規約(改善案参照)
    let s = format!("{packed:06}");
    let major = &s[0..2];
    let minor = &s[2..4];
    let patch = &s[4..6];
    format!(
        "{}.{}.{}",
        major.trim_start_matches('0').parse::<u32>().unwrap_or(0),
        minor.trim_start_matches('0').parse::<u32>().unwrap_or(0),
        patch.trim_start_matches('0').parse::<u32>().unwrap_or(0)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use aurora_core::EventBus;
    use wasmtime::Module;

    /// テスト用: 最小限のWATモジュール(alloc/on_load/aurora_metadata_versionのみ)。
    /// 実際のRustツールチェイン(wasm32-wasip1)ビルドに依存せず、
    /// wasmtimeがWATを直接コンパイルできる機能を使ってCIを軽量に保つ。
    const MINIMAL_WAT: &str = r#"
        (module
            (import "aurora" "log" (func $log (param i32 i32)))
            (memory (export "memory") 1)
            (data (i32.const 0) "hello from wasm")
            (func (export "aurora_metadata_version") (result i32)
                i32.const 10000)
            (func (export "on_load")
                i32.const 0
                i32.const 15
                call $log)
        )
    "#;

    fn write_temp_wasm(wat: &str) -> PathBuf {
        let engine = create_engine().unwrap();
        let module = Module::new(&engine, wat).unwrap();
        let bytes = module.serialize().unwrap();
        let path = std::env::temp_dir().join(format!("aurora_wasm_test_{}.cwasm", uuid_like()));
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn uuid_like() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64
    }

    #[test]
    fn loads_and_extracts_version() {
        // 注: serialize()したモジュールをModule::from_fileで読むにはdeserializeが必要なため、
        // ここではModule::newから直接instantiateする経路を別途用意するのが実運用上望ましい。
        // 簡略化のため、このテストではWATソースを直接コンパイルする経路を検証する。
        let engine = create_engine().unwrap();
        let module = Module::new(&engine, MINIMAL_WAT).unwrap();

        let wasi = wasmtime_wasi::preview1::WasiCtxBuilder::new().build();
        let bus = EventBus::new(4);
        let host_state = HostState {
            wasi,
            plugin_id: "com.test.wat".into(),
            granted: vec![],
            event_bus: bus,
            scratch: Vec::new(),
        };
        let mut store = Store::new(&engine, host_state);
        store.set_fuel(DEFAULT_FUEL).unwrap();

        let mut linker: Linker<HostState> = Linker::new(&engine);
            wasmtime_wasi::preview1::add_to_linker_sync(&mut linker, |s: &mut HostState| &mut s.wasi).unwrap();
        register_host_functions(&mut linker).unwrap();

        let instance = linker.instantiate(&mut store, &module).unwrap();

        let version_fn = instance
            .get_typed_func::<(), i32>(&mut store, "aurora_metadata_version")
            .unwrap();
        let version = version_fn.call(&mut store, ()).unwrap();
        assert_eq!(version, 10000);
    }

    #[test]
    fn fuel_exhaustion_traps_infinite_loop() {
        const INFINITE_LOOP_WAT: &str = r#"
            (module
                (func (export "on_load")
                    (loop $l
                        br $l))
            )
        "#;
        let engine = create_engine().unwrap();
        let module = Module::new(&engine, INFINITE_LOOP_WAT).unwrap();

        let wasi = wasmtime_wasi::sync::WasiCtxBuilder::new().build();
        let bus = EventBus::new(4);
        let host_state = HostState {
            wasi,
            plugin_id: "com.test.loop".into(),
            granted: vec![],
            event_bus: bus,
            scratch: Vec::new(),
        };
        let mut store = Store::new(&engine, host_state);
        // 小さいFuelで即座にトラップさせ、テストを高速に終わらせる
        store.set_fuel(1000).unwrap();

        let mut linker: Linker<HostState> = Linker::new(&engine);
        wasmtime_wasi::sync::add_to_linker(&mut linker, |s: &mut HostState| &mut s.wasi).unwrap();
        register_host_functions(&mut linker).unwrap();

        let instance = linker.instantiate(&mut store, &module).unwrap();
        let on_load = instance
            .get_typed_func::<(), ()>(&mut store, "on_load")
            .unwrap();

        // Fuel切れでErr(trap)になるはず = 無限ループがハングせず強制終了する
        assert!(on_load.call(&mut store, ()).is_err());
    }
}
