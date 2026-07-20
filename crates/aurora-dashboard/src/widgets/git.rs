use super::Widget;
use crate::stats::GitStats;
use aurora_core::{
    draw::{DrawCommand, Style},
    window::Rect,
    error::Result,
};
use std::path::Path;
use git2::Repository;

pub struct GitWidget {
    stats: GitStats,
}

impl GitWidget {
    pub fn new() -> Self {
        Self {
            stats: GitStats {
                total_repos: 0,
                repos_with_changes: 0,
            },
        }
    }

    fn count_git_repos(path: &Path) -> u32 {
        let mut count = 0;
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() && Repository::discover(&path).is_ok() {
                    count += 1;
                }
            }
        }
        count
    }
}
#[async_trait::async_trait]
impl Widget for GitWidget {
    fn title(&self) -> &str {
        "Git"
    }

    fn render(&self, area: Rect) -> Vec<DrawCommand> {
        let mut commands = Vec::new();

        let line = format!(
            " 📚 Repos: {}/{} with changes ",
            self.stats.repos_with_changes, self.stats.total_repos
        );
        commands.push(DrawCommand::Text {
            x: 1,
            y: 1,
            content: line,
            style: Style {
                fg: Some((0xff, 0x55, 0x00)),
                ..Default::default()
            },
        });

        commands
    }

    async fn update(&mut self) -> Result<()> {
        let home = dirs::home_dir().unwrap_or_else(|| std::path::PathBuf::from("/"));
        self.stats.total_repos = Self::count_git_repos(&home);
        self.stats.repos_with_changes = (self.stats.total_repos / 2).max(0); // Placeholder
        Ok(())
    }
}
