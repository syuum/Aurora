use aurora_core::window::Rect;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridLayout {
    pub cols: u16,
    pub rows: u16,
    pub spacing: u16,
}

impl GridLayout {
    pub fn new(area: Rect) -> Self {
        let cols = (area.w / 40).max(1);
        let rows = (area.h / 10).max(1);
        Self {
            cols,
            rows,
            spacing: 1,
        }
    }

    pub fn cell_width(&self, total_width: u16) -> u16 {
        (total_width - (self.cols - 1) * self.spacing) / self.cols
    }

    pub fn cell_height(&self, total_height: u16) -> u16 {
        (total_height - (self.rows - 1) * self.spacing) / self.rows
    }

    pub fn cell_rect(&self, col: u16, row: u16, total_width: u16, total_height: u16) -> Rect {
        let cell_w = self.cell_width(total_width);
        let cell_h = self.cell_height(total_height);
        let x = col * (cell_w + self.spacing) as u16;
        let y = row * (cell_h + self.spacing) as u16;

        Rect {
            x: x as i32,
            y: y as i32,
            w: cell_w,
            h: cell_h,
        }
    }
}
