pub mod explorer;
pub mod tree;
pub mod grid;
pub mod preview;
pub mod git;
pub mod clipboard;

pub use explorer::ExplorerWindow;
pub use git::GitStatus;
pub use preview::Preview;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewMode {
    Tree,
    Grid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: std::time::SystemTime,
    pub git_status: GitStatus,
}

impl FileEntry {
    pub fn new(
        path: PathBuf,
        is_dir: bool,
        size: u64,
        modified: std::time::SystemTime,
        git_status: GitStatus,
    ) -> Self {
        Self {
            path,
            is_dir,
            size,
            modified,
            git_status,
        }
    }

    pub fn name(&self) -> Option<&str> {
        self.path.file_name()?.to_str()
    }

    pub fn icon(&self) -> &'static str {
        if self.is_dir {
            "📁"
        } else {
            match self.path.extension().and_then(|s| s.to_str()) {
                Some("md") => "📄",
                Some("rs") => "🦀",
                Some("toml") => "⚙️",
                Some("json") => "📋",
                Some("txt") => "📝",
                Some("png") | Some("jpg") | Some("jpeg") | Some("gif") => "🖼️",
                Some("mp4") | Some("mkv") | Some("avi") => "🎬",
                Some("mp3") | Some("wav") | Some("flac") => "🎵",
                Some("zip") | Some("tar") | Some("gz") => "📦",
                _ => "📄",
            }
        }
    }

    pub fn format_size(&self) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
        let mut size = self.size as f64;
        let mut unit_idx = 0;

        while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
            size /= 1024.0;
            unit_idx += 1;
        }

        format!("{:.1} {}", size, UNITS[unit_idx])
    }
}
