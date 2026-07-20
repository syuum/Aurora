use crate::Block;
use aurora_core::{
    draw::{DrawCommand, Style},
    window::Rect,
};

pub fn render_document(
    document: &crate::Document,
    area: Rect,
    scroll_offset: u32,
    _code_theme: &str,
) -> Vec<DrawCommand> {
    let mut commands = Vec::new();
    let mut y = 0u16;
    let mut current_offset = 0u32;

    // Header
    let header = " 📝 Markdown Viewer ";
    commands.push(DrawCommand::Text {
        x: 1,
        y,
        content: header.to_string(),
        style: Style {
            bold: true,
            fg: Some((0x0d, 0xd0, 0xff)),
            ..Default::default()
        },
    });
    y += 2;

    // Document blocks
    for block in &document.blocks {
        let block_height = block.render_height();

        // Skip if block is before scroll offset
        if current_offset + block_height as u32 <= scroll_offset {
            current_offset += block_height as u32;
            continue;
        }

        // Stop if we've reached the bottom
        if y + 2 >= area.h as u16 {
            break;
        }

        let cmds = render_block(block, area, y);
        commands.extend(cmds);
        y = y.saturating_add(block_height);
        current_offset += block_height as u32;
    }

    // Footer
    commands.push(DrawCommand::Text {
        x: 1,
        y: area.h as u16 - 1,
        content: " [j/k]Scroll [f/b]Page [q]Quit ".to_string(),
        style: Style {
            fg: Some((0x88, 0x88, 0x88)),
            ..Default::default()
        },
    });

    commands
}

fn render_block(block: &Block, area: Rect, y: u16) -> Vec<DrawCommand> {
    let mut commands = Vec::new();

    match block {
        Block::Heading { level, content } => {
            let prefix = "#".repeat(*level as usize);
            let line = format!(" {} {}", prefix, content);
            commands.push(DrawCommand::Text {
                x: 1,
                y,
                content: line,
                style: Style {
                    bold: true,
                    fg: Some((0xff, 0x88, 0x00)),
                    ..Default::default()
                },
            });
        }
        Block::Paragraph(content) => {
            let mut current_y = y;
            for line in wrap_text(content, area.w as usize - 2) {
                if current_y >= area.h as u16 - 1 {
                    break;
                }
                commands.push(DrawCommand::Text {
                    x: 2,
                    y: current_y,
                    content: line,
                    style: Style::default(),
                });
                current_y += 1;
            }
        }
        Block::CodeBlock { lang, code } => {
            commands.push(DrawCommand::Text {
                x: 1,
                y,
                content: format!(" ```{}", lang),
                style: Style {
                    fg: Some((0x00, 0xdd, 0xaa)),
                    ..Default::default()
                },
            });
            let mut current_y = y + 1;
            for line in code.lines().take(5) {
                if current_y >= area.h as u16 - 1 {
                    break;
                }
                commands.push(DrawCommand::Text {
                    x: 3,
                    y: current_y,
                    content: line.to_string(),
                    style: Style {
                        fg: Some((0xaa, 0xaa, 0x00)),
                        ..Default::default()
                    },
                });
                current_y += 1;
            }
            if code.lines().count() > 5 {
                commands.push(DrawCommand::Text {
                    x: 3,
                    y: current_y,
                    content: format!("  ... {} more lines", code.lines().count() - 5),
                    style: Style {
                        fg: Some((0x88, 0x88, 0x88)),
                        ..Default::default()
                    },
                });
            }
        }
        Block::List { items, ordered } => {
            let mut current_y = y;
            for (idx, item) in items.iter().enumerate() {
                if current_y >= area.h as u16 - 1 {
                    break;
                }
                let prefix = if *ordered {
                    format!(" {}. ", idx + 1)
                } else {
                    " • ".to_string()
                };
                commands.push(DrawCommand::Text {
                    x: 2,
                    y: current_y,
                    content: format!(" {}{}", prefix, item),
                    style: Style::default(),
                });
                current_y += 1;
            }
        }
        Block::Blockquote(content) => {
            for line in wrap_text(content, area.w as usize - 4) {
                commands.push(DrawCommand::Text {
                    x: 3,
                    y,
                    content: format!(" | {}", line),
                    style: Style {
                        fg: Some((0x88, 0x88, 0x88)),
                        italic: true,
                        ..Default::default()
                    },
                });
            }
        }
        Block::HorizontalRule => {
            let rule = "─".repeat(area.w as usize - 2);
            commands.push(DrawCommand::Text {
                x: 1,
                y,
                content: format!(" {} ", rule),
                style: Style {
                    fg: Some((0x44, 0x44, 0x44)),
                    ..Default::default()
                },
            });
        }
        Block::Image { alt, .. } => {
            commands.push(DrawCommand::Text {
                x: 2,
                y,
                content: format!(" 🖼️  {}", alt),
                style: Style {
                    fg: Some((0x00, 0xdd, 0xff)),
                    ..Default::default()
                },
            });
        }
        Block::Link { text, url } => {
            commands.push(DrawCommand::Text {
                x: 2,
                y,
                content: format!(" 🔗 {} ({})", text, url),
                style: Style {
                    fg: Some((0x55, 0x00, 0xff)),
                    ..Default::default()
                },
            });
        }
        Block::Mermaid(_) => {
            commands.push(DrawCommand::Text {
                x: 2,
                y,
                content: " [Mermaid diagram - rendering requires display server]".to_string(),
                style: Style {
                    fg: Some((0x88, 0x88, 0x88)),
                    ..Default::default()
                },
            });
        }
        Block::LaTeX(_) => {
            commands.push(DrawCommand::Text {
                x: 2,
                y,
                content: " [LaTeX formula - rendering requires display server]".to_string(),
                style: Style {
                    fg: Some((0x88, 0x88, 0x88)),
                    ..Default::default()
                },
            });
        }
        _ => {}
    }

    commands
}

fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current_line = String::new();

    for word in text.split_whitespace() {
        if current_line.len() + word.len() + 1 > width {
            if !current_line.is_empty() {
                lines.push(current_line.clone());
                current_line.clear();
            }
        }
        if !current_line.is_empty() {
            current_line.push(' ');
        }
        current_line.push_str(word);
    }

    if !current_line.is_empty() {
        lines.push(current_line);
    }

    lines
}
