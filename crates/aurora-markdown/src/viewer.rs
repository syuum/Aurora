use crate::Document;
use aurora_core::{
    event::{Event, InputEvent},
    window::{AuroraWindow, Rect},
    draw::{DrawCommand, Style},
    error::{Result, WindowId},
};
use std::path::Path;

pub struct MarkdownViewer {
    id: WindowId,
    document: Document,
    scroll_offset: u32,
    line_height: u16,
    code_theme: String,
}

impl MarkdownViewer {
    pub async fn load_file(id: WindowId, path: &Path) -> Result<Self> {
        let content = tokio::fs::read_to_string(path).await?;
        let document = Document::parse(&content)?;
        Ok(Self {
            id,
            document,
            scroll_offset: 0,
            line_height: 1,
            code_theme: "dracula".into(),
        })
    }

    pub fn scroll_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(3);
    }

    pub fn scroll_down(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_add(3);
    }

    pub fn page_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(20);
    }

    pub fn page_down(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_add(20);
    }
}

impl AuroraWindow for MarkdownViewer {
    fn id(&self) -> WindowId {
        self.id
    }

    fn title(&self) -> &str {
        "Markdown Viewer"
    }

    fn handle_event(&mut self, event: &Event) -> Result<()> {
        match event {
            Event::Input(InputEvent::Key { code, .. }) => {
                match code.as_str() {
                    "Up" | "k" => self.scroll_up(),
                    "Down" | "j" => self.scroll_down(),
                    "PageUp" | "b" => self.page_up(),
                    "PageDown" | "f" => self.page_down(),
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn render(&self, area: Rect) -> Vec<DrawCommand> {
        crate::renderer::render_document(&self.document, area, self.scroll_offset, &self.code_theme)
    }
}
