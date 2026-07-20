use aurora_core::{Event, Result};

use crate::context::PluginContext;
use crate::metadata::PluginMetadata;

/// すべてのRustプラグインが実装するトレイト。
/// Lua/JS/WASMホストもこれと同等の3フックをそれぞれの言語ランタイムで
/// 呼び出せるようにブリッジする(Phase 6で対応)。
pub trait AuroraPlugin: Send {
    fn metadata(&self) -> PluginMetadata;
    fn on_load(&mut self, ctx: &mut PluginContext) -> Result<()>;
    fn on_event(&mut self, event: &Event, ctx: &mut PluginContext) -> Result<()>;
    fn on_unload(&mut self, ctx: &mut PluginContext) -> Result<()>;
}

/// cdylibプラグインが公開しなければならないシンボル。
/// `#[no_mangle] pub extern "C" fn aurora_plugin_create() -> *mut dyn AuroraPlugin`
/// という生のFFI関数だと trait object を跨いだABI互換性の保証が難しいため、
/// 実際には`abi_stable`導入までの暫定として「同一Rustコンパイラでのみ動作保証」
/// のシンプルなvtable形式にしている(改善案参照)。
pub type PluginCreateFn = unsafe extern "C" fn() -> *mut (dyn AuroraPlugin + 'static);
pub const PLUGIN_CREATE_SYMBOL: &[u8] = b"aurora_plugin_create";