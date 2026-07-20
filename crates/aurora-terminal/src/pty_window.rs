use std::io::{Read, Write};
use std::sync::mpsc::{self, Receiver};

use aurora_core::{AuroraWindow, DrawCommand, Event, InputEvent, Rect, Result, WindowId};
use portable_pty::{native_pty_system, CommandBuilder, PtySize};

use crate::grid::TermGrid;
use crate::parser::feed;

/// PTY上でシェル(またはコマンド)を起動し、AuroraWindowとして振る舞う実装。
/// 「Everything is a Window」原則に従い、Terminalは特別扱いされない
/// ただのAuroraWindow実装の1つ。
pub struct PtyWindow {
    id: WindowId,
    title: String,
    grid: TermGrid,
    current_style: aurora_core::Style,
    writer: Box<dyn Write + Send>,
    output_rx: Receiver<Vec<u8>>,
}

impl PtyWindow {
    pub fn spawn(id: WindowId, cols: u16, rows: u16, shell: Option<&str>) -> Result<Self> {
        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 })
            .map_err(|e| aurora_core::AuroraError::Plugin(format!("pty open failed: {e}")))?;

        let shell_cmd = shell.unwrap_or(if cfg!(windows) { "powershell.exe" } else { "/bin/sh" });
        let cmd = CommandBuilder::new(shell_cmd);

        pair.slave
            .spawn_command(cmd)
            .map_err(|e| aurora_core::AuroraError::Plugin(format!("spawn failed: {e}")))?;

        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| aurora_core::AuroraError::Plugin(format!("clone reader failed: {e}")))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(|e| aurora_core::AuroraError::Plugin(format!("take writer failed: {e}")))?;

        // PTYの読み取りはブロッキングI/Oなので専用スレッドへ逃がし、
        // Window側(同期的なrender/handle_event)とはチャンネル経由で疎結合にする。
        let (tx, rx) = mpsc::channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break, // プロセス終了
                    Ok(n) => {
                        if tx.send(buf[..n].to_vec()).is_err() {
                            break; // 受信側がdropされた
                        }
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(Self {
            id,
            title: format!("Terminal ({shell_cmd})"),
            grid: TermGrid::new(cols, rows),
            current_style: aurora_core::Style::default(),
            writer,
            output_rx: rx,
        })
    }

    /// 非ブロッキングでPTY出力を取り込み、gridへ反映する。
    /// aurora-shellの描画ループから毎フレーム呼ばれる想定(pollベース)。
    pub fn pump_output(&mut self) {
        while let Ok(bytes) = self.output_rx.try_recv() {
            feed(&mut self.grid, &mut self.current_style, &bytes);
        }
    }
}

impl AuroraWindow for PtyWindow {
    fn id(&self) -> WindowId {
        self.id
    }

    fn title(&self) -> &str {
        &self.title
    }

    fn handle_event(&mut self, event: &Event) -> Result<()> {
        if let Event::Input(InputEvent::Key { code, .. }) = event {
            // 最小実装: 印字可能な1文字キーのみPTYへ送る。
            // 実際にはmodifiers込みでエスケープシーケンス化する必要がある(改善案参照)。
            if code.chars().count() == 1 {
                self.writer.write_all(code.as_bytes())?;
                self.writer.flush()?;
            } else if code == "Enter" {
                self.writer.write_all(b"\r")?;
                self.writer.flush()?;
            } else if code == "Backspace" {
                self.writer.write_all(&[0x7f])?;
                self.writer.flush()?;
            }
        }
        Ok(())
    }

    fn render(&self, _area: Rect) -> Vec<DrawCommand> {
        let mut commands = Vec::with_capacity(self.grid.rows as usize);

        for y in 0..self.grid.rows {
            let mut line = String::with_capacity(self.grid.cols as usize);
            // 簡易実装: 行全体を1つのStyleでまとめて出力(セルごとのStyle変化は
            // 改善案の「run単位DrawCommand生成」で対応予定)
            for x in 0..self.grid.cols {
                if let Some(cell) = self.grid.get(x, y) {
                    line.push(cell.ch);
                }
            }
            commands.push(DrawCommand::Text {
                x: 0,
                y,
                content: line,
                style: aurora_core::Style::default(),
            });
        }

        commands
    }

    fn on_resize(&mut self, new_size: (u32, u32)) {
        self.grid.resize(new_size.0 as u16, new_size.1 as u16);
    }
}