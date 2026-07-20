use serde::{Deserialize, Serialize};

/// Workspace 1つぶんのスナップショット。
/// 仕様通り「開いているWindow / サイズ / 位置 / テーマ / Dock」を保存する。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceSnapshot {
    pub name: String,
    pub theme_name: String,
    pub windows: Vec<SavedWindow>,
    pub dock: DockState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedWindow {
    /// どのアプリ/プラグインの窓かを示す識別子(例: "aurora.terminal", "com.aurora.spotify")
    pub app_id: String,
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub z_index: i32,
    pub minimized: bool,
    pub maximized: bool,
    pub always_on_top: bool,
    /// アプリ固有の復元用データ(例: Terminalなら起動時のシェルコマンド、
    /// Explorerならカレントディレクトリ)。中身はアプリ側がJSON Valueとして自由に定義。
    pub app_state: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DockState {
    pub favorites: Vec<String>,   // app_id のリスト
    pub pinned_order: Vec<String>,
}