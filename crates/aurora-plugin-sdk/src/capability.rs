use serde::{Deserialize, Serialize};

/// プラグインが要求する権限。Marketplace/インストール時にユーザーへ提示され、
/// 実行時はPluginContext生成側(Host)がこの許可範囲外のAPI呼び出しを拒否する。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Capability {
    Filesystem(PathScope),
    Clipboard,
    Network(NetworkScope),
    Notification,
    WindowManagement,
    Storage,
    Settings,
    Terminal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PathScope {
    /// プラグイン専用ディレクトリのみ(デフォルトで安全側)
    PluginData,
    /// ユーザーのホームディレクトリ配下すべて
    Home,
    /// 任意の絶対パス(最も強い権限、Marketplaceで警告表示対象)
    FullSystem,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum NetworkScope {
    /// 特定ホストのみ(例: "api.spotify.com")
    Host(String),
    Any,
}