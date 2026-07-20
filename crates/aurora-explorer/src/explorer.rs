use crate::{FileEntry, GitStatus, Preview, ViewMode};
use aurora_core::{
    event::{Event, InputEvent},
    window::{AuroraWindow, Rect},
    draw::{DrawCommand, Style},
    error::{Result, WindowId},
};
use lru::LruCache;
use std::path::PathBuf;
use std::num::NonZeroUsize;
use tracing::debug;

pub struct ExplorerWindow {
    pub id: WindowId,
    pub root_path: PathBuf,
    pub current_path: PathBuf,
    pub entries: Vec<FileEntry>,
    pub view_mode: ViewMode,
    pub selected_index: usize,
    pub preview_cache: LruCache<PathBuf, Preview>,
    pub scroll_offset: usize,
    pub clipboard: Vec<PathBuf>,
}

impl ExplorerWindow {
    pub fn new(id: WindowId, root_path: PathBuf) -> Result<Self> {
        let entries = crate::tree::load_entries(&root_path)?;
        Ok(Self {
            id,
            root_path: root_path.clone(),
            current_path: root_path,
            entries,
            view_mode: ViewMode::Tree,
            selected_index: 0,
            preview_cache: LruCache::new(NonZeroUsize::new(32).unwrap()),
            scroll_offset: 0,
            clipboard: Vec::new(),
        })
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.selected_index < self.entries.len().saturating_sub(1) {
            self.selected_index += 1;
        }
    }

    pub fn open_selected(&mut self) -> Result<()> {
        if let Some(entry) = self.entries.get(self.selected_index) {
            if entry.is_dir {
                self.current_path = entry.path.clone();
                self.entries = crate::tree::load_entries(&self.current_path)?;
                self.selected_index = 0;
                self.scroll_offset = 0;
                debug!("Opened directory: {:?}", self.current_path);
            }
        }
        Ok(())
    }

    pub fn go_to_parent(&mut self) -> Result<()> {
        if let Some(parent) = self.current_path.parent() {
            if parent != self.current_path {
                self.current_path = parent.to_path_buf();
                self.entries = crate::tree::load_entries(&self.current_path)?;
                self.selected_index = 0;
                self.scroll_offset = 0;
                debug!("Went to parent: {:?}", self.current_path);
            }
        }
        Ok(())
    }

    pub fn toggle_view_mode(&mut self) {
        self.view_mode = match self.view_mode {
            ViewMode::Tree => ViewMode::Grid,
            ViewMode::Grid => ViewMode::Tree,
        };
        debug!("Toggled view mode to: {:?}", self.view_mode);
    }

    pub fn copy_file(&mut self) -> Result<()> {
        if let Some(entry) = self.entries.get(self.selected_index) {
            self.clipboard = vec![entry.path.clone()];
            debug!("Copied: {:?}", entry.path);
        }
        Ok(())
    }

    pub fn paste_file(&mut self) -> Result<()> {
        for src in &self.clipboard {
            crate::clipboard::copy_file(src, &self.current_path)?;
            debug!("Pasted: {:?} -> {:?}", src, self.current_path);
        }
        self.entries = crate::tree::load_entries(&self.current_path)?;
        Ok(())
    }

    pub fn delete_selected(&mut self) -> Result<()> {
        if let Some(entry) = self.entries.get(self.selected_index) {
            crate::clipboard::delete_file(&entry.path)?;
            debug!("Deleted: {:?}", entry.path);
            self.entries = crate::tree::load_entries(&self.current_path)?;
            if self.selected_index >= self.entries.len() {
                self.selected_index = self.entries.len().saturating_sub(1);
            }
        }
        Ok(())
    }
}

impl AuroraWindow for ExplorerWindow {
    fn id(&self) -> WindowId {
        self.id
    }

    fn title(&self) -> &str {
        "Explorer"
    }

    fn handle_event(&mut self, event: &Event) -> Result<()> {
        match event {
            Event::Input(InputEvent::Key { code, .. }) => {
                match code.as_str() {
                    "Up" | "k" => self.move_up(),
                    "Down" | "j" => self.move_down(),
                    "Right" | "l" | "Enter" => self.open_selected()?,
                    "Left" | "h" | "Backspace" => self.go_to_parent()?,
                    "t" => self.toggle_view_mode(),
                    "c" => self.copy_file()?,
                    "v" => self.paste_file()?,
                    "d" => self.delete_selected()?,
                    _ => {}
                }
            }
            Event::WindowResized { .. } => {
                // Handle resize if needed
            }
            _ => {}
        }
        Ok(())
    }

    fn render(&self, area: Rect) -> Vec<DrawCommand> {
        match self.view_mode {
            ViewMode::Tree => crate::tree::render_tree(self, area),
            ViewMode::Grid => crate::grid::render_grid(self, area),
        }
    }

    fn on_resize(&mut self, _new_size: (u32, u32)) {
        // Handle resize
    }
}
