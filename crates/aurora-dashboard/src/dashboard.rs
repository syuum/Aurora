use crate::{DashboardConfig, GridLayout, SystemStats};
use crate::widgets::*;
use aurora_core::{
    event::{Event, InputEvent},
    window::{AuroraWindow, Rect},
    draw::DrawCommand,
    error::{Result, WindowId},
};
use std::time::Instant;

pub struct DashboardWindow {
    id: WindowId,
    config: DashboardConfig,
    layout: GridLayout,
    widgets: Vec<Box<dyn Widget + Send>>,
    stats: SystemStats,
    last_update: Instant,
}

impl DashboardWindow {
    pub fn new(id: WindowId, config: DashboardConfig) -> Self {
        let widgets: Vec<Box<dyn Widget + Send>> = vec![
            Box::new(CpuWidget::new()) as Box<dyn Widget + Send>,
            Box::new(MemoryWidget::new()) as Box<dyn Widget + Send>,
            Box::new(DiskWidget::new()) as Box<dyn Widget + Send>,
            Box::new(BatteryWidget::new()) as Box<dyn Widget + Send>,
            Box::new(DockerWidget::new()) as Box<dyn Widget + Send>,
            Box::new(GitWidget::new()) as Box<dyn Widget + Send>,
            Box::new(MediaWidget::new()) as Box<dyn Widget + Send>,
        ];

        Self {
            id,
            config,
            layout: GridLayout::new(Rect { x: 0, y: 0, w: 120, h: 30 }),
            widgets,
            stats: SystemStats::default(),
            last_update: Instant::now(),
        }
    }

    pub async fn update_stats(&mut self) -> Result<()> {
        if self.last_update.elapsed() >= self.config.refresh_interval {
            for widget in &mut self.widgets {
                let _ = widget.update().await;
            }
            self.last_update = Instant::now();
        }
        Ok(())
    }
}

impl AuroraWindow for DashboardWindow {
    fn id(&self) -> WindowId {
        self.id
    }

    fn title(&self) -> &str {
        "Dashboard"
    }

    fn handle_event(&mut self, event: &Event) -> Result<()> {
        match event {
            Event::Input(InputEvent::Key { code, .. }) => {
                match code.as_str() {
                    "r" => {
                        // Refresh
                        self.last_update = Instant::now();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn render(&self, area: Rect) -> Vec<DrawCommand> {
        let mut commands = Vec::new();

        // Header
        let header = " 📊 System Dashboard ";
        commands.push(aurora_core::draw::DrawCommand::Text {
            x: 1,
            y: 0,
            content: header.to_string(),
            style: aurora_core::draw::Style {
                bold: true,
                fg: Some((0x0d, 0xd0, 0xff)),
                ..Default::default()
            },
        });

        // Widgets in grid
        let mut widget_idx = 0;
        for row in 0..self.layout.rows {
            for col in 0..self.layout.cols {
                if widget_idx >= self.widgets.len() {
                    break;
                }

                let cell_rect = self.layout.cell_rect(col, row, area.w as u16, area.h as u16);
                if cell_rect.y as u16 + 2 > area.h as u16 {
                    break;
                }

                let widget_cmds = self.widgets[widget_idx].render(cell_rect);
                commands.extend(widget_cmds);
                widget_idx += 1;
            }
        }

        // Footer
        let footer = " [r]Refresh [q]Quit ";
        commands.push(aurora_core::draw::DrawCommand::Text {
            x: 1,
            y: area.h as u16 - 1,
            content: footer.to_string(),
            style: aurora_core::draw::Style {
                fg: Some((0x88, 0x88, 0x88)),
                ..Default::default()
            },
        });

        commands
    }

    fn on_resize(&mut self, new_size: (u32, u32)) {
        self.layout = GridLayout::new(Rect {
            x: 0,
            y: 0,
            w: new_size.0 ,
            h: new_size.1 ,
        });
    }
}
