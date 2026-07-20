use boa_engine::{Context, Source};

use crate::error::{HostError, Result};

/// Boa Contextを生成する。BoaはデフォルトでNode.js APIやファイルシステムへの
/// アクセスを一切提供しない(ブラウザ相当の最小限のECMAScript実行環境)ため、
/// 仕様の「Node.js依存なし」「Sandbox実行」は自然に満たされる。
/// 追加のグローバル(setTimeout等)もBoa標準では提供されないため、
/// 必要な機能はすべてこちらでHost関数として明示的に注入する。
pub fn create_sandboxed_js() -> Result<Context> {
    let context = Context::default();
    Ok(context)
}

/// スクリプトを評価するだけのヘルパー(構文エラー等をHostErrorへ変換)
pub fn eval_script(ctx: &mut Context, source: &str) -> Result<()> {
    ctx.eval(Source::from_bytes(source))
        .map(|_| ())
        .map_err(|e| HostError::LoadFailed(format!("js eval failed: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use boa_engine::JsValue;

    #[test]
    fn sandboxed_js_allows_basic_computation() {
        let mut ctx = create_sandboxed_js().unwrap();
        let result = ctx.eval(Source::from_bytes("1 + 2")).unwrap();
        assert_eq!(result.as_number().unwrap(), 3.0);
    }

    #[test]
    fn sandboxed_js_has_no_filesystem_access() {
        let mut ctx = create_sandboxed_js().unwrap();
        // Boaは標準でrequire/fsを提供しないため未定義(=undefined)になる
        let result = ctx.eval(Source::from_bytes("typeof require")).unwrap();
        assert_eq!(result.as_string().unwrap().to_std_string_escaped(), "undefined");
    }

    #[test]
    fn sandboxed_js_has_no_process_object() {
        let mut ctx = create_sandboxed_js().unwrap();
        let result = ctx.eval(Source::from_bytes("typeof process")).unwrap();
        assert_eq!(result.as_string().unwrap().to_std_string_escaped(), "undefined");
    }
}