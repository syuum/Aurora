use aurora_core::{AuroraWindow, Rect, WindowFlags, WindowId, WindowMode};

/// WMが管理する1Windowぶんの状態。
/// 実際の描画ロジックは`inner`(AuroraWindow実装)に委譲し、
/// WMは位置・サイズ・フォーカス・重なり順だけを管理する(単一責任)。
pub struct WindowEntry {
    pub id: WindowId,
    pub rect: Rect,
    pub z_index: i32,
    pub mode: WindowMode,
    pub flags: WindowFlags,
    pub inner: Box<dyn AuroraWindow>,
}

impl WindowEntry {
    pub fn new(inner: Box<dyn AuroraWindow>, rect: Rect) -> Self {
        let id = inner.id();
        Self {
            id,
            rect,
            z_index: 0,
            mode: WindowMode::Floating,
            flags: WindowFlags::default(),
            inner,
        }
    }

    pub fn is_visible(&self) -> bool {
        !self.flags.minimized
    }
}