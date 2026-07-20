use crate::error::{Result, WindowId};

#[derive(Debug, Clone, Copy, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowMode {
    Floating,
    Tiled,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct WindowFlags {
    pub always_on_top: bool,
    pub minimized: bool,
    pub maximized: bool,
    pub fullscreen: bool,
    pub transparent_alpha: Option<u8>, // 0-255
}

/// 全てのアプリ(Terminal, Explorer, ...)が実装する共通トレイト。
/// 「Everything is a Window」の中核。
pub trait AuroraWindow: Send {
    fn id(&self) -> WindowId;
    fn title(&self) -> &str;

    /// 入力イベントを受け取り、内部状態を変更する
    fn handle_event(&mut self, event: &crate::event::Event) -> Result<()>;

    /// 現在の状態から描画命令列を生成する(Rendererはこれだけを見ればよい)
    fn render(&self, area: Rect) -> Vec<crate::draw::DrawCommand>;

    /// リサイズ時に呼ばれる(内部レイアウト再計算などに使う)
    fn on_resize(&mut self, _new_size: (u32, u32)) {}
}