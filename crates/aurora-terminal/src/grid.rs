use aurora_core::Style;

/// PTYからの出力を蓄積するための、Terminal専用の内部セルバッファ。
/// aurora-renderer::Frame とは別物: こちらはANSIエスケープの解釈結果を
/// 保持するWindow内部の状態であり、render()時にDrawCommandへ変換される。
#[derive(Debug, Clone)]
pub struct TermCell {
    pub ch: char,
    pub style: Style,
}

impl Default for TermCell {
    fn default() -> Self {
        Self { ch: ' ', style: Style::default() }
    }
}

pub struct TermGrid {
    pub cols: u16,
    pub rows: u16,
    cells: Vec<TermCell>,
    pub cursor_x: u16,
    pub cursor_y: u16,
}

impl TermGrid {
    pub fn new(cols: u16, rows: u16) -> Self {
        Self {
            cols,
            rows,
            cells: vec![TermCell::default(); cols as usize * rows as usize],
            cursor_x: 0,
            cursor_y: 0,
        }
    }

    fn idx(&self, x: u16, y: u16) -> usize {
        y as usize * self.cols as usize + x as usize
    }

    pub fn get(&self, x: u16, y: u16) -> Option<&TermCell> {
        if x >= self.cols || y >= self.rows {
            return None;
        }
        self.cells.get(self.idx(x, y))
    }

    pub fn put_char(&mut self, ch: char, style: Style) {
        if self.cursor_x >= self.cols {
            self.newline();
        }
        let i = self.idx(self.cursor_x, self.cursor_y);
        if let Some(cell) = self.cells.get_mut(i) {
            *cell = TermCell { ch, style };
        }
        self.cursor_x += 1;
    }

    pub fn newline(&mut self) {
        self.cursor_x = 0;
        if self.cursor_y + 1 >= self.rows {
            self.scroll_up();
        } else {
            self.cursor_y += 1;
        }
    }

    fn scroll_up(&mut self) {
        // 1行分先頭を捨てて全体を1行上へシフト(簡易スクロールバック無し版)
        let cols = self.cols as usize;
        self.cells.drain(0..cols);
        self.cells.resize(cols * self.rows as usize, TermCell::default());
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        let mut new_cells = vec![TermCell::default(); cols as usize * rows as usize];
        for y in 0..self.rows.min(rows) {
            for x in 0..self.cols.min(cols) {
                if let Some(c) = self.get(x, y) {
                    let i = y as usize * cols as usize + x as usize;
                    new_cells[i] = c.clone();
                }
            }
        }
        self.cols = cols;
        self.rows = rows;
        self.cells = new_cells;
        self.cursor_x = self.cursor_x.min(cols.saturating_sub(1));
        self.cursor_y = self.cursor_y.min(rows.saturating_sub(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_char_advances_cursor() {
        let mut grid = TermGrid::new(10, 5);
        grid.put_char('A', Style::default());
        assert_eq!(grid.cursor_x, 1);
        assert_eq!(grid.get(0, 0).unwrap().ch, 'A');
    }

    #[test]
    fn newline_resets_x_and_advances_y() {
        let mut grid = TermGrid::new(10, 5);
        grid.put_char('A', Style::default());
        grid.newline();
        assert_eq!(grid.cursor_x, 0);
        assert_eq!(grid.cursor_y, 1);
    }

    #[test]
    fn scroll_up_when_reaching_bottom() {
        let mut grid = TermGrid::new(5, 2);
        grid.put_char('X', Style::default());
        grid.newline(); // y=1
        grid.newline(); // bottom reached -> scroll_up, y stays at 1
        assert_eq!(grid.cursor_y, 1);
        // scroll後、元の"X"は流れて消えているはず
        assert_eq!(grid.get(0, 0).unwrap().ch, ' ');
    }

    #[test]
    fn resize_preserves_overlapping_cells() {
        let mut grid = TermGrid::new(5, 5);
        grid.put_char('Z', Style::default());
        grid.resize(10, 10);
        assert_eq!(grid.get(0, 0).unwrap().ch, 'Z');
        assert_eq!(grid.cols, 10);
    }
}