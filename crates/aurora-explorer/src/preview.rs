use serde::{Deserialize, Serialize};
use std::path::Path;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Preview {
    Text(String),
    Image {
        width: u16,
        height: u16,
        data: Vec<u8>,
    },
    Markdown(String),
    Binary,
}

impl Preview {
    pub async fn load(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?;

        match extension {
            "txt" | "md" | "json" | "toml" | "yaml" | "yml" | "rs" | "py" | "js" | "ts" => {
                if let Ok(content) = fs::read_to_string(path) {
                    let lines: Vec<&str> = content.lines().collect();
                    let preview = lines[..lines.len().min(100)].join("\n");
                    return Some(Preview::Text(preview));
                }
            }
            "png" | "jpg" | "jpeg" | "gif" | "bmp" => {
                if let Ok(image_data) = fs::read(path) {
                    // Simple placeholder: just store the raw data
                    // In a real implementation, we'd decode and display it
                    return Some(Preview::Image {
                        width: 32,
                        height: 32,
                        data: image_data[..image_data.len().min(1024)].to_vec(),
                    });
                }
            }
            _ => return Some(Preview::Binary),
        }
        None
    }

    pub fn description(&self) -> String {
        match self {
            Self::Text(content) => {
                let lines = content.lines().count();
                let bytes = content.len();
                format!("Text: {} lines, {} bytes", lines, bytes)
            }
            Self::Image { width, height, data } => {
                format!("Image: {}x{} ({} bytes)", width, height, data.len())
            }
            Self::Markdown(content) => {
                let lines = content.lines().count();
                format!("Markdown: {} lines", lines)
            }
            Self::Binary => "Binary file".to_string(),
        }
    }
}
