use aurora_core::Rect;
use aurora_renderer::{Cell, Frame};

use crate::manager::WindowManager;

/// 複数WindowのDrawCommandを1枚のFrameに合成する。
/// draw_order()の順(奥から手前)でループし、後勝ちで上書きすることで
/// 「手前のWindowが奥のWindowを隠す」を素直に表現する。
pub fn compose(wm: &WindowManager, screen: Rect) -> Frame {
    let mut frame = Frame::new(screen.w as u16, screen.h as u16);

    for id in wm.draw_order() {
        let Some(entry) = wm.get(id) else { continue };
        let commands = entry.inner.render(entry.rect);

        for cmd in commands {
            apply_command(&mut frame, entry.rect, cmd);
        }
    }

    frame
}

fn apply_command(frame: &mut Frame, window_rect: Rect, cmd: aurora_core::DrawCommand) {
    use aurora_core::DrawCommand::*;

    match cmd {
        Text { x, y, content, style } => {
            let abs_x = window_rect.x as i32 + x as i32;
            let abs_y = window_rect.y as i32 + y as i32;
            for (i, ch) in content.chars().enumerate() {
                let cx = abs_x + i as i32;
                if cx < 0 || abs_y < 0 {
                    continue;
                }
                frame.set(cx as u16, abs_y as u16, Cell { ch, style: style.clone() });
            }
        }
        Rect { x, y, w, h, style, .. } => {
            let abs_x = window_rect.x as i32 + x as i32;
            let abs_y = window_rect.y as i32 + y as i32;
            for dy in 0..h {
                for dx in 0..w {
                    let cx = abs_x + dx as i32;
                    let cy = abs_y + dy as i32;
                    if cx < 0 || cy < 0 {
                        continue;
                    }
                    frame.set(cx as u16, cy as u16, Cell { ch: ' ', style: style.clone() });
                }
            }
        }
        Clear { x, y, w, h } => {
            let abs_x = window_rect.x as i32 + x as i32;
            let abs_y = window_rect.y as i32 + y as i32;
            for dy in 0..h {
                for dx in 0..w {
                    let cx = abs_x + dx as i32;
                    let cy = abs_y + dy as i32;
                    if cx < 0 || cy < 0 {
                        continue;
                    }
                    frame.set(cx as u16, cy as u16, Cell::default());
                }
            }
        }
        // Image合成はPhase 10でレイヤー方式に差し替え予定(将来の拡張ポイント参照)
        Image { .. } => {}
    }
}