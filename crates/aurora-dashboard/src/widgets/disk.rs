use super::Widget;
use crate::stats::DiskStats;
use aurora_core::{
    draw::{DrawCommand, Style},
    window::Rect,
    error::Result,
};
use sysinfo::System;
use std::collections::VecDeque;

pub struct DiskWidget {
    disks: VecDeque<DiskStats>,
}

impl DiskWidget {
    pub fn new() -> Self {
        Self {
            disks: VecDeque::new(),
        }
    }
}
#[async_trait::async_trait]
impl Widget for DiskWidget {
    fn title(&self) -> &str {
        "Disk"
    }

    fn render(&self, area: Rect) -> Vec<DrawCommand> {
        let mut commands = Vec::new();
        let mut y = 0u16;

        // Title
        commands.push(DrawCommand::Text {
            x: 1,
            y,
            content: " Disk Usage ".to_string(),
            style: Style {
                bold: true,
                fg: Some((0x00, 0xdd, 0xaa)),
                ..Default::default()
            },
        });
        y += 1;

        // Disks
        for disk in &self.disks {
            if y >= area.h as u16 - 1 {
                break;
            }

            let bar_width = ((disk.percent / 100.0) * (area.w as f32 - 25.0)) as u16;
            let bar = "█".repeat(bar_width.min(20) as usize);
            let empty = " ".repeat(20 - bar_width.min(20) as usize);

            let line = format!(
                " {}: [{}{}] {:.1}%",
                disk.mount_point, bar, empty, disk.percent
            );
            commands.push(DrawCommand::Text {
                x: 1,
                y,
                content: line,
                style: Style {
                    fg: Some((0x00, 0xdd, 0xaa)),
                    ..Default::default()
                },
            });
            y += 1;
        }

        commands
    }

    async fn update(&mut self) -> Result<()> {
        self.disks.clear();
        
        // sysinfo 30.0.0 の新しいAPIを使ってディスクリストを取得
        let disks = sysinfo::Disks::new_with_refreshed_list();
        
        for disk in &disks {
            let total = disk.total_space();
            let available = disk.available_space();
            let used = total - available;

            self.disks.push_back(DiskStats {
                mount_point: disk.mount_point().to_string_lossy().to_string(),
                total_bytes: total,
                available_bytes: available,
                used_bytes: used,
                percent: (used as f32 / total as f32) * 100.0,
            });
        }

        Ok(())
    }
}
