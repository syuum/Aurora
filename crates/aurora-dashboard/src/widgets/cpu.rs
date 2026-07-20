use super::Widget;
use crate::stats::CpuStats;
use aurora_core::{
    draw::{DrawCommand, Style},
    window::Rect,
    error::Result,
};
use std::collections::VecDeque;
use sysinfo::{System, SystemExt, ProcessorExt};

pub struct CpuWidget {
    stats: CpuStats,
}

impl CpuWidget {
    pub fn new() -> Self {
        Self {
            stats: CpuStats {
                usage_percent: 0.0,
                cores: num_cpus::get() as u32,
                frequency_mhz: 0.0,
                history: VecDeque::with_capacity(60),
            },
        }
    }

    fn render_graph(&self, area: Rect) -> Vec<DrawCommand> {
        let mut commands = Vec::new();
        let mut x = 1u16;

        for &value in &self.stats.history {
            let height = ((value / 100.0) * area.h as f32) as u16;
            let char = match height {
                0..=1 => "▁",
                2..=3 => "▂",
                4..=5 => "▃",
                6..=7 => "▄",
                8..=9 => "▅",
                10..=11 => "▆",
                12..=13 => "▇",
                _ => "█",
            };

            commands.push(DrawCommand::Text {
                x,
                y: area.h as u16 - 1,
                content: char.to_string(),
                style: Style {
                    fg: Some((0xff, 0x88, 0x00)),
                    ..Default::default()
                },
            });
            x += 1;
            if x >= area.w as u16 - 1 {
                break;
            }
        }

        commands
    }
}

impl Widget for CpuWidget {
    fn title(&self) -> &str {
        "CPU"
    }

    fn render(&self, area: Rect) -> Vec<DrawCommand> {
        let mut commands = Vec::new();
        let mut y = 0u16;

        // Title
        let title = format!(" CPU: {:.1}% ({} cores) ", self.stats.usage_percent, self.stats.cores);
        commands.push(DrawCommand::Text {
            x: 1,
            y,
            content: title,
            style: Style {
                bold: true,
                fg: Some((0xff, 0x88, 0x00)),
                ..Default::default()
            },
        });
        y += 1;

        // Graph
        let graph_area = Rect {
            x: area.x,
            y: area.y + y as i32,
            w: area.w,
            h: area.h - y,
        };
        commands.extend(self.render_graph(graph_area));

        commands
    }

    async fn update(&mut self) -> Result<()> {
        let mut sys = System::new_all();
        sys.refresh_all();

        let cpu_usage: f32 = sys.processors().iter().map(|p| p.cpu_usage()).sum::<f32>()
            / sys.processors().len() as f32;
        self.stats.usage_percent = cpu_usage;

        self.stats.history.push_back(cpu_usage);
        if self.stats.history.len() > 60 {
            self.stats.history.pop_front();
        }

        Ok(())
    }
}
