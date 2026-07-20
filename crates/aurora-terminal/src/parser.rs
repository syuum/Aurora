use aurora_core::Style;
use vte::{Params, Parser, Perform};

use crate::grid::TermGrid;

/// vte::Perform を実装し、PTYの生バイト列(ANSIエスケープ含む)を
/// TermGridへの操作に変換する。SGR(色/装飾)のうち基本的なものだけ最初は対応。
pub struct TermPerformer<'a> {
    pub grid: &'a mut TermGrid,
    pub current_style: Style,
}

impl<'a> Perform for TermPerformer<'a> {
    fn print(&mut self, c: char) {
        self.grid.put_char(c, self.current_style.clone());
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' => self.grid.newline(),
            b'\r' => self.grid.cursor_x = 0,
            b'\t' => {
                let next_tab = (self.grid.cursor_x / 8 + 1) * 8;
                self.grid.cursor_x = next_tab.min(self.grid.cols.saturating_sub(1));
            }
            _ => {}
        }
    }

    fn csi_dispatch(&mut self, params: &Params, _intermediates: &[u8], _ignore: bool, action: char) {
        if action == 'm' {
            self.apply_sgr(params);
        }
        // カーソル移動系(CUP, CUU等)はPhase拡張で追加(改善案参照)
    }
}

impl<'a> TermPerformer<'a> {
    fn apply_sgr(&mut self, params: &Params) {
        for param in params.iter() {
            match param {
                [0] => self.current_style = Style::default(),
                [1] => self.current_style.bold = true,
                [3] => self.current_style.italic = true,
                [30..=37, ..] => {
                    self.current_style.fg = Some(ansi_16_to_rgb(param[0] as u8 - 30));
                }
                [40..=47, ..] => {
                    self.current_style.bg = Some(ansi_16_to_rgb(param[0] as u8 - 40));
                }
                _ => {}
            }
        }
    }
}

fn ansi_16_to_rgb(code: u8) -> (u8, u8, u8) {
    const PALETTE: [(u8, u8, u8); 8] = [
        (0, 0, 0), (205, 0, 0), (0, 205, 0), (205, 205, 0),
        (0, 0, 238), (205, 0, 205), (0, 205, 205), (229, 229, 229),
    ];
    PALETTE[(code as usize) % 8]
}

/// バイト列をgridへ反映するエントリポイント
pub fn feed(grid: &mut TermGrid, style: &mut Style, bytes: &[u8]) {
    let mut parser = Parser::new();
    let mut performer = TermPerformer { grid, current_style: style.clone() };
    // bytes スライスをそのまま直接渡します
    parser.advance(&mut performer, bytes); 
    *style = performer.current_style;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_plain_text() {
        let mut grid = TermGrid::new(20, 5);
        let mut style = Style::default();
        feed(&mut grid, &mut style, b"Hello");
        assert_eq!(grid.get(0, 0).unwrap().ch, 'H');
        assert_eq!(grid.get(4, 0).unwrap().ch, 'o');
    }

    #[test]
    fn feed_newline_moves_cursor() {
        let mut grid = TermGrid::new(20, 5);
        let mut style = Style::default();
        feed(&mut grid, &mut style, b"Hi\r\nBye");
        assert_eq!(grid.get(0, 1).unwrap().ch, 'B');
    }

    #[test]
    fn feed_sgr_bold_sets_style() {
        let mut grid = TermGrid::new(20, 5);
        let mut style = Style::default();
        // ESC [ 1 m  = bold on, then "X"
        feed(&mut grid, &mut style, b"\x1b[1mX");
        assert!(grid.get(0, 0).unwrap().style.bold);
    }

    #[test]
    fn feed_sgr_reset_clears_style() {
        let mut grid = TermGrid::new(20, 5);
        let mut style = Style::default();
        feed(&mut grid, &mut style, b"\x1b[1m\x1b[0mX");
        assert!(!grid.get(0, 0).unwrap().style.bold);
    }
}