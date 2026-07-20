use mlua::{Lua, StdLib};

use crate::error::{HostError, Result};

/// Lua仮想マシンをCapabilityに応じたサンドボックス構成で生成する。
/// 仕様の「Sandbox実行」を満たすため、危険な標準ライブラリ
/// (io, os, package のロード機能等)はデフォルトで除外し、
/// 必要なAPIはすべてHost関数として明示的に注入する方式にする。
pub fn create_sandboxed_lua() -> Result<Lua> {
    // StdLibのビットフラグで許可するライブラリを絞る。
    // TABLE/STRING/MATH等の「計算用」ライブラリのみ許可し、
    // IO/OS(ファイル直接操作・環境変数・プロセス起動)は完全除外。
    let libs = StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::BIT | StdLib::UTF8;

    let lua = Lua::new_with(libs, mlua::LuaOptions::new())
        .map_err(|e| HostError::LoadFailed(format!("lua init failed: {e}")))?;

    // 万一 StdLib フラグ漏れがあっても二重に塞ぐ: 危険なグローバルを明示的にnil化
    let globals = lua.globals();
    for dangerous in ["dofile", "loadfile", "load", "require", "collectgarbage"] {
        let _ = globals.set(dangerous, mlua::Value::Nil);
    }

    Ok(lua)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sandboxed_lua_allows_basic_computation() {
        let lua = create_sandboxed_lua().unwrap();
        let result: i64 = lua.load("return 1 + 2").eval().unwrap();
        assert_eq!(result, 3);
    }

    #[test]
    fn sandboxed_lua_blocks_io_library() {
        let lua = create_sandboxed_lua().unwrap();
        // io ライブラリはStdLibで除外しているのでnilのはず
        let result: mlua::Value = lua.load("return io").eval().unwrap();
        assert!(matches!(result, mlua::Value::Nil));
    }

    #[test]
    fn sandboxed_lua_blocks_os_library() {
        let lua = create_sandboxed_lua().unwrap();
        let result: mlua::Value = lua.load("return os").eval().unwrap();
        assert!(matches!(result, mlua::Value::Nil));
    }

    #[test]
    fn sandboxed_lua_blocks_dangerous_globals() {
        let lua = create_sandboxed_lua().unwrap();
        let result: mlua::Value = lua.load("return require").eval().unwrap();
        assert!(matches!(result, mlua::Value::Nil));
    }
}