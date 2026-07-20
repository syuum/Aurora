use super::Widget;
use crate::stats::DockerStats;
use aurora_core::{
    draw::{DrawCommand, Style},
    window::Rect,
    error::Result,
};

pub struct DockerWidget {
    stats: DockerStats,
}

impl DockerWidget {
    pub fn new() -> Self {
        Self {
            stats: DockerStats {
                total_containers: 0,
                running_containers: 0,
                paused_containers: 0,
            },
        }
    }
}

#[async_trait::async_trait]
impl Widget for DockerWidget {
    fn title(&self) -> &str {
        "Docker"
    }

    fn render(&self, area: Rect) -> Vec<DrawCommand> {
        let mut commands = Vec::new();

        let line = format!(
            " 🐳 Running: {}/{} ",
            self.stats.running_containers, self.stats.total_containers
        );
        commands.push(DrawCommand::Text {
            x: 1,
            y: 1,
            content: line,
            style: Style {
                fg: Some((0x00, 0xaa, 0xff)),
                ..Default::default()
            },
        });

        commands
    }

    async fn update(&mut self) -> Result<()> {
        // In a real implementation, this would call the Docker API
        // For now, we'll use placeholder values
        self.stats.total_containers = 5;
        self.stats.running_containers = 3;
        self.stats.paused_containers = 1;
        Ok(())
    }
}
