use std::io::{stdout, Stdout, Write};

use aurora_core::{Result, Style};
use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{self, ClearType},
};

use crate::backend::{detect_graphics_capability, GraphicsCapability, TerminalBackend};
use crate::cell::Frame;
use crate::diff::diff_frames;

pub struct AnsiBackend {
    out: Stdout,
    capability: GraphicsCapability,
}

impl AnsiBackend {
    pub fn new() -> Result<Self> {
        terminal::enable_raw_mode()?;
        let mut out = stdout();
        queue!(out, terminal::EnterAlternateScreen, terminal::Clear(ClearType::All))?;
        out.flush()?;

        Ok(Self { out, capability: detect_graphics_capability() })
    }

    fn style_to_colors(style: &Style) -> (Option<Color>, Option<Color>) {
        let fg = style.fg.map(|(r, g, b)| Color::Rgb { r, g, b });
        let bg = style.bg.map(|(r, g, b)| Color::Rgb { r, g, b });
        (fg, bg)
    }
}

impl TerminalBackend for AnsiBackend {
    fn capability(&self) -> GraphicsCapability {
        self.capability
    }

    /// 変化したrunだけをカーソル移動+文字出力で書く。
    /// フルスクリーン再描画をしないため、大画面でも差分が小さければ高速。
    fn flush_diff(&mut self, prev: &Frame, next: &Frame) -> Result<()> {
        let runs = diff_frames(prev, next);

        for run in runs {
            queue!(self.out, MoveTo(run.x, run.y))?;

            let mut buf = String::new();
            let mut last_style: Option<Style> = None;

            for i in 0..run.len {
                let cell = next.get(run.x + i, run.y).expect("in-bounds by construction");

                if last_style.as_ref() != Some(&cell.style) {
                    if !buf.is_empty() {
                        queue!(self.out, Print(&buf))?;
                        buf.clear();
                    }
                    let (fg, bg) = Self::style_to_colors(&cell.style);
                    if let Some(fg) = fg {
                        queue!(self.out, SetForegroundColor(fg))?;
                    }
                    if let Some(bg) = bg {
                        queue!(self.out, SetBackgroundColor(bg))?;
                    }
                    last_style = Some(cell.style.clone());
                }
                buf.push(cell.ch);
            }
            if !buf.is_empty() {
                queue!(self.out, Print(&buf))?;
            }
            queue!(self.out, ResetColor)?;
        }

        self.out.flush()?;
        Ok(())
    }

    fn resize(&mut self, _width: u16, _height: u16) -> Result<()> {
        // 実際のセルバッファ側のresizeは呼び出し元(WM)がFrame::resizeで行う。
        // ここでは端末側の再描画トリガーのみ担当。
        queue!(self.out, terminal::Clear(ClearType::All))?;
        self.out.flush()?;
        Ok(())
    }
}

impl Drop for AnsiBackend {
    fn drop(&mut self) {
        let _ = queue!(self.out, terminal::LeaveAlternateScreen);
        let _ = self.out.flush();
        let _ = terminal::disable_raw_mode();
    }
}