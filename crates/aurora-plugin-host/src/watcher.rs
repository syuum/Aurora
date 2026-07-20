use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};

use notify::{RecursiveMode, Watcher};

use crate::error::{HostError, Result};

/// プラグインバイナリの変更を検知し、`PluginManager::reload`を
/// 呼ぶべきタイミングを通知するだけのシンプルな監視機構。
/// 実際のreload呼び出しはaurora-shellのメインループ側が
/// このReceiverをpollして行う(PluginManagerとファイル監視の責務分離)。
pub struct HotReloadWatcher {
    _watcher: notify::RecommendedWatcher,
    pub events: Receiver<PathBuf>,
}

impl HotReloadWatcher {
    pub fn new(plugin_dir: impl AsRef<std::path::Path>) -> Result<Self> {
        let (tx, rx) = channel();

        let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            if let Ok(event) = res {
                if matches!(event.kind, notify::EventKind::Modify(_) | notify::EventKind::Create(_)) {
                    for path in event.paths {
                        let _ = tx.send(path);
                    }
                }
            }
        })
        .map_err(|e| HostError::LoadFailed(format!("watcher init failed: {e}")))?;

        watcher
            .watch(plugin_dir.as_ref(), RecursiveMode::NonRecursive)
            .map_err(|e| HostError::LoadFailed(format!("watch failed: {e}")))?;

        Ok(Self { _watcher: watcher, events: rx })
    }
}