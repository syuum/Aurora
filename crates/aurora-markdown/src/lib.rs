pub mod viewer;
pub mod parser;
pub mod renderer;
pub mod mermaid;
pub mod latex;

pub use viewer::MarkdownViewer;
pub use parser::Document;
pub use renderer::MarkdownRenderer;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Block {
    Heading { level: u8, content: String },
    Paragraph(String),
    CodeBlock { lang: String, code: String },
    List { items: Vec<String>, ordered: bool },
    Blockquote(String),
    Table { headers: Vec<String>, rows: Vec<Vec<String>> },
    Mermaid(String),
    LaTeX(String),
    HorizontalRule,
    Image { src: String, alt: String },
    Link { text: String, url: String },
}

impl Block {
    pub fn render_height(&self) -> u16 {
        match self {
            Block::Heading { .. } => 2,
            Block::Paragraph(s) => ((s.len() / 80).max(1) + 1) as u16,
            Block::CodeBlock { code, .. } => ((code.lines().count() + 2).min(10)) as u16,
            Block::List { items, .. } => (items.len() + 1) as u16,
            Block::Blockquote(s) => ((s.len() / 70).max(1) + 1) as u16,
            Block::Table { rows, .. } => (rows.len() + 3) as u16,
            Block::Mermaid(_) => 8,
            Block::LaTeX(_) => 3,
            Block::HorizontalRule => 1,
            Block::Image { .. } => 4,
            Block::Link { .. } => 1,
        }
    }
}
