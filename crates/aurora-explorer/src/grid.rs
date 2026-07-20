use crate::ExplorerWindow;
use aurora_core::{
    draw::{DrawCommand, Style},
    window::Rect,
};

pub fn render_grid(explorer: &ExplorerWindow, area: Rect) -> Vec<DrawCommand> {
    let mut commands = Vec::new();
    let mut y = 0u16;
    let cols_per_row = (area.w as usize) / 20;
    let cols_per_row = if cols_per_row < 1 { 1 } else { cols_per_row };

    // Header
    let header = format!(" Grid View: {} ", explorer.current_path.display());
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

    // Grid layout
    let mut col = 0;
    for (idx, entry) in explorer.entries.iter().enumerate() {
        if y >= area.h as u16 - 2 {
            break;
        }

        let is_selected = idx == explorer.selected_index;
        let x = (col * 20 + 2) as u16;

        let bg_color = if is_selected {
            Some((0x44, 0x44, 0x44))
        } else {
            None
        };

        // Item: icon + name truncated to 15 chars
        let name = entry.name().unwrap_or("unknown");
        let truncated = if name.len() > 12 {
            format!("{}...", &name[..9])
        } else {
            name.to_string()
        };

        let item = format!("{} {}", entry.icon(), truncated);
        commands.push(DrawCommand::Text {
            x,
            y,
            content: item,
            style: Style {
                fg: if is_selected { Some((0xff, 0xff, 0xff)) } else { None },
                bg: bg_color,
                ..Default::default()
            },
        });

        col += 1;
        if col >= cols_per_row {
            col = 0;
            y += 1;
        }
    }

    // Footer
    commands.push(DrawCommand::Text {
        x: 1,
        y: area.h as u16 - 1,
        content: " [t]Switch View [j/k]Navigate ".to_string(),
        style: Style {
            fg: Some((0x88, 0x88, 0x88)),
            ..Default::default()
        },
    });

    commands
}
