use super::Widget;
use aurora_core::{
    draw::{DrawCommand, Style},
    window::Rect,
    error::Result,
};

pub struct MediaWidget {
    is_playing: bool,
    current_track: String,
    artist: String,
}

impl MediaWidget {
    pub fn new() -> Self {
        Self {
            is_playing: false,
            current_track: "No track".to_string(),
            artist: "Unknown".to_string(),
        }
    }
}

#[async_trait::async_trait]
impl Widget for MediaWidget {
    fn title(&self) -> &str {
        "Media"
    }

    fn render(&self, area: Rect) -> Vec<DrawCommand> {
        let mut commands = Vec::new();

        let status = if self.is_playing { "▶" } else { "⏸" };
        let line = format!(
            " {} {} - {} ",
            status, self.current_track, self.artist
        );
        commands.push(DrawCommand::Text {
            x: 1,
            y: 1,
            content: line,
            style: Style {
                fg: Some((0xff, 0x00, 0x7f)),
                ..Default::default()
            },
        });

        commands
    }

    async fn update(&mut self) -> Result<()> {
        // Placeholder: would integrate with media control APIs
        Ok(())
    }
}
