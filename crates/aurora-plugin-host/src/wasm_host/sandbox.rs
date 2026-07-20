use wasmtime::{Config, Engine};

use crate::error::{HostError, Result};

/// wasmtime Engineを生成する。
/// - `consume_fuel(true)`: 仕様の「高い安全性」を満たすため、無限ループする
///   悪意ある/バグのあるWASMモジュールを一定命令数で強制停止できるようにする
///   (Lua/JS版で「改善案」に留まっていたFuel機構を、WASMでは最初から必須要件にする)。
/// - `wasm_multi_memory`等の危険/非標準機能は有効化しない(デフォルトのまま)。
pub fn create_engine() -> Result<Engine> {
    let mut config = Config::new();
    config.consume_fuel(true);

    Engine::new(&config).map_err(|e| HostError::LoadFailed(format!("wasmtime engine init failed: {e}")))
}

/// 1回の実行あたりに消費してよいFuel量。
/// 命令数の目安であり、正確な対応関係はwasmtimeのバージョンに依存する。
/// 悪意あるプラグインの無限ループを一定時間で打ち切るための安全弁。
pub const DEFAULT_FUEL: u64 = 10_000_000;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_creation_succeeds() {
        assert!(create_engine().is_ok());
    }
}