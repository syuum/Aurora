use crate::{FileEntry, ExplorerWindow};
use aurora_core::{
    draw::{DrawCommand, Style},
    window::Rect,
    error::Result,
};
use git2::Repository;
use std::path::{Path, PathBuf};
use std::fs;

pub fn load_entries(path: &Path) -> Result<Vec<FileEntry>> {
    let mut entries = Vec::new();
    let git_statuses = get_git_statuses(path).unwrap_or_default();

    // Add parent directory entry
    if let Some(parent) = path.parent() {
        if parent != path {
            entries.push(FileEntry::new(
                parent.to_path_buf(),
                true,
                0,
                std::time::SystemTime::now(),
                crate::git::GitStatus::Committed,
            ));
        }
    }

    // Load directory contents
    if let Ok(dir_entries) = fs::read_dir(path) {
        for entry in dir_entries.flatten() {
            if let Ok(metadata) = entry.metadata() {
                let path = entry.path();
                let file_name = path.file_name().unwrap_or_default().to_string_lossy();
                
                // Skip hidden files
                if file_name.starts_with('.') {
                    continue;
                }

                let git_status = git_statuses
                    .get(file_name.as_ref())
                    .copied()
                    .unwrap_or(crate::git::GitStatus::Untracked);

                entries.push(FileEntry::new(
                    path,
                    metadata.is_dir(),
                    metadata.len(),
                    metadata.modified().unwrap_or(std::time::SystemTime::now()),
                    git_status,
                ));
            }
        }
    }

    // Sort: directories first, then by name
    entries.sort_by(|a, b| {
        match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.path.cmp(&b.path),
        }
    });

    Ok(entries)
}

fn get_git_statuses(path: &Path) -> Result<std::collections::HashMap<String, crate::git::GitStatus>> {
    let mut statuses = std::collections::HashMap::new();

    if let Ok(repo) = Repository::discover(path) {
        if let Ok(mut status_options) = git2::StatusOptions::new() {
            status_options.include_untracked(true);

            if let Ok(statuses_iter) = repo.statuses(Some(&status_options)) {
                for entry in statuses_iter.iter() {
                    let status = entry.status();
                    let path_str = entry.path().unwrap_or("").to_string();
                    
                    let git_status = if status.contains(git2::Status::IGNORED) {
                        crate::git::GitStatus::Ignored
                    } else if status.contains(git2::Status::WT_NEW) {
                        crate::git::GitStatus::Untracked
                    } else if status.contains(git2::Status::WT_MODIFIED)
                        || status.contains(git2::Status::INDEX_MODIFIED)
                    {
                        crate::git::GitStatus::Modified
                    } else {
                        crate::git::GitStatus::Committed
                    };

                    if let Some(name) = path_str.split('/').next() {
                        statuses.insert(name.to_string(), git_status);
                    }
                }
            }
        }
    }

    Ok(statuses)
}

pub fn render_tree(explorer: &ExplorerWindow, area: Rect) -> Vec<DrawCommand> {
    let mut commands = Vec::new();
    let mut y = 0u16;

    // Header
    let header = format!(" {} ", explorer.current_path.display());
    commands.push(DrawCommand::Text {
        x: 1,
        y,
        content: header,
        style: Style {
            bold: true,
            fg: Some((0x0d, 0xd0, 0xff)),
            ..Default::default()
        },
    });
    y += 2;

    // File list
    for (idx, entry) in explorer.entries.iter().enumerate() {
        if y >= area.h as u16 {
            break;
        }

        let is_selected = idx == explorer.selected_index;
        let bg_color = if is_selected {
            Some((0x44, 0x44, 0x44))
        } else {
            None
        };

        let status_icon = match entry.git_status {
            crate::git::GitStatus::Committed => "✓",
            crate::git::GitStatus::Modified => "~",
            crate::git::GitStatus::Untracked => "✗",
            crate::git::GitStatus::Ignored => "⊘",
        };

        let line = format!(
            " {} {} {:<30} {} {}",
            entry.icon(),
            status_icon,
            entry.name().unwrap_or("unknown"),
            entry.format_size(),
            ""
        );

        commands.push(DrawCommand::Text {
            x: 1,
            y,
            content: line,
            style: Style {
                fg: if is_selected { Some((0xff, 0xff, 0xff)) } else { None },
                bg: bg_color,
                ..Default::default()
            },
        });
        y += 1;
    }

    // Footer
    if y < area.h as u16 {
        let footer = format!(
            " [t]Tree/Grid [c]Copy [v]Paste [d]Delete [j/k]Navigate "
        );
        commands.push(DrawCommand::Text {
            x: 1,
            y: area.h as u16 - 1,
            content: footer,
            style: Style {
                fg: Some((0x88, 0x88, 0x88)),
                ..Default::default()
            },
        });
    }

    commands
}
