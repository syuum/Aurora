use aurora_core::Result;
use crate::cell::Frame;

/// 端末が対応している画像描画プロトコル。起動時に自動検出する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsCapability {
    Kitty,
    Sixel,
    ITerm2,
    UnicodeOnly,
}

/// Rendererが依存する最小インターフェース。
/// ANSI実装の他、将来GPUバックエンド(Phase 10)を追加してもWM/Window側は変更不要。
pub trait TerminalBackend {
    fn capability(&self) -> GraphicsCapability;
    fn flush_diff(&mut self, prev: &Frame, next: &Frame) -> Result<()>;
    fn resize(&mut self, width: u16, height: u16) -> Result<()>;
}

/// 環境変数から画像プロトコルを推定する。
/// 検出優先度: Kitty > iTerm2 > Sixel(terminfo簡易チェック) > Unicode fallback
pub fn detect_graphics_capability() -> GraphicsCapability {
    if std::env::var("KITTY_WINDOW_ID").is_ok() {
        return GraphicsCapability::Kitty;
    }
    if let Ok(term_program) = std::env::var("TERM_PROGRAM") {
        if term_program == "iTerm.app" {
            return GraphicsCapability::ITerm2;
        }
    }
    if let Ok(term) = std::env::var("TERM") {
        if term.contains("sixel") {
            return GraphicsCapability::Sixel;
        }
    }
    GraphicsCapability::UnicodeOnly
}