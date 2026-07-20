use super::Widget;
use crate::stats::MemoryStats;
use aurora_core::{
    draw::{DrawCommand, Style},
    window::Rect,
    error::Result,
};
use sysinfo::System;

pub struct MemoryWidget {
    stats: MemoryStats,
}

impl MemoryWidget {
    pub fn new() -> Self {
        Self {
            stats: MemoryStats {
                total_mb: 0,
                used_mb: 0,
                available_mb: 0,
                percent: 0.0,
            },
        }
    }

    fn render_bar(&self, area: Rect) -> Vec<DrawCommand> {
        let mut commands = Vec::new();
        let bar_width = (area.w as f32 * (self.stats.percent / 100.0)) as u16;

        let bar = "█".repeat(bar_width.min(area.w as u16 - 2) as usize);
        let empty = " ".repeat((area.w as u16 - 2 - bar_width.min(area.w as u16 - 2)) as usize);

        commands.push(DrawCommand::Text {
            x: 1,
            y: area.y as u16,
            content: format!("[{}{}]", bar, empty),
            style: Style {
                fg: Some((0x00, 0xdd, 0xff)),
                ..Default::default()
            },
        });

        commands
    }
}
#[async_trait::async_trait]
impl Widget for MemoryWidget {
    fn title(&self) -> &str {
        "Memory"
    }

    fn render(&self, area: Rect) -> Vec<DrawCommand> {
        let mut commands = Vec::new();
        let mut y = 0u16;

        // Title
        let title = format!(
            " Memory: {:.1}MB / {:.1}MB ({:.1}%) ",
            self.stats.used_mb, self.stats.total_mb, self.stats.percent
        );
        commands.push(DrawCommand::Text {
            x: 1,
            y,
            content: title,
            style: Style {
                bold: true,
                fg: Some((0x00, 0xdd, 0xff)),
                ..Default::default()
            },
        });
        y += 1;

        // Bar
        let bar_area = Rect {
            x: area.x,
            y: area.y + y as i32,
            w: area.w,
            h: area.h - y as u32,
        };
        commands.extend(self.render_bar(bar_area));

        commands
    }

    async fn update(&mut self) -> Result<()> {
        let mut sys = System::new_all();
        sys.refresh_all();

        self.stats.total_mb = sys.total_memory();
        self.stats.used_mb = sys.used_memory();
        self.stats.available_mb = sys.available_memory();
        self.stats.percent = (self.stats.used_mb as f32 / self.stats.total_mb as f32) * 100.0;

        Ok(())
    }
}
