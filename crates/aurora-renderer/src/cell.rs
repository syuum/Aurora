use aurora_core::Style;

/// 画面上の1文字分の状態。差分描画の最小単位。
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub style: Style,
}

impl Default for Cell {
    fn default() -> Self {
        Self { ch: ' ', style: Style::default() }
    }
}

impl PartialEq for Style {
    fn eq(&self, other: &Self) -> bool {
        self.fg == other.fg
            && self.bg == other.bg
            && self.bold == other.bold
            && self.italic == other.italic
    }
}

/// 画面全体を表すセルバッファ。前フレームとの比較対象になる「状態そのもの」。
/// Virtual DOMを使わず、このバッファ自体が唯一の真実(single source of truth)。
#[derive(Debug, Clone)]
pub struct Frame {
    pub width: u16,
    pub height: u16,
    cells: Vec<Cell>,
}

impl Frame {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            cells: vec![Cell::default(); width as usize * height as usize],
        }
    }

    #[inline]
    fn idx(&self, x: u16, y: u16) -> usize {
        y as usize * self.width as usize + x as usize
    }

    pub fn get(&self, x: u16, y: u16) -> Option<&Cell> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.cells.get(self.idx(x, y))
    }

    pub fn set(&mut self, x: u16, y: u16, cell: Cell) {
        if x >= self.width || y >= self.height {
            return; // 画面外への書き込みは無視(Window側のクリッピング責務は別途 aurora-wm で保証)
        }
        let i = self.idx(x, y);
        self.cells[i] = cell;
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        let mut new_cells = vec![Cell::default(); width as usize * height as usize];
        // 既存内容をできる範囲でコピー(リサイズ時のちらつき軽減)
        for y in 0..self.height.min(height) {
            for x in 0..self.width.min(width) {
                let old = self.get(x, y).cloned().unwrap_or_default();
                let i = y as usize * width as usize + x as usize;
                new_cells[i] = old;
            }
        }
        self.width = width;
        self.height = height;
        self.cells = new_cells;
    }

    pub fn clear(&mut self) {
        self.cells.iter_mut().for_each(|c| *c = Cell::default());
    }
}