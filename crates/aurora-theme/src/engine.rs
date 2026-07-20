use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use aurora_core::{Event, EventBus, Result};
use notify::{RecursiveMode, Watcher};

use crate::schema::Theme;

/// 現在のThemeを保持し、ファイル変更を検知してHot Reloadする。
/// `Arc<RwLock<Theme>>` により、複数Widgetから同時に読み取り可能。
pub struct ThemeEngine {
    current: Arc<RwLock<Theme>>,
    path: PathBuf,
    event_bus: EventBus,
    _watcher: Option<notify::RecommendedWatcher>, // dropさせないために保持
}

impl ThemeEngine {
    pub fn load(path: impl AsRef<Path>, event_bus: EventBus) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let theme = Self::read_theme(&path).unwrap_or_default();

        Ok(Self {
            current: Arc::new(RwLock::new(theme)),
            path,
            event_bus,
            _watcher: None,
        })
    }

    fn read_theme(path: &Path) -> Result<Theme> {
        let content = std::fs::read_to_string(path)?;
        let theme: Theme = serde_json::from_str(&content)?;
        Ok(theme)
    }

    pub fn current(&self) -> Theme {
        self.current.read().expect("theme lock poisoned").clone()
    }

    pub fn handle(&self) -> Arc<RwLock<Theme>> {
        Arc::clone(&self.current)
    }

    /// ファイル監視を開始する。変更検知のたびに再読込し、
    /// 成功したら`Event::ThemeChanged`をEventBusへ流す(仕様: リアルタイム反映)。
    pub fn watch(&mut self) -> Result<()> {
        let current = Arc::clone(&self.current);
        let path_clone = self.path.clone();
        let bus = self.event_bus.clone();

        let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            if res.is_err() {
                return;
            }
            match Self::read_theme(&path_clone) {
                Ok(new_theme) => {
                    let name = new_theme.name.clone();
                    if let Ok(mut guard) = current.write() {
                        *guard = new_theme;
                    }
                    bus.publish(Event::ThemeChanged(name));
                }
                Err(_) => {
                    // 不正なJSONの場合は無視して現状維持(壊れたテーマで即クラッシュさせない)
                }
            }
        })
        .map_err(|e| aurora_core::AuroraError::Plugin(format!("watcher init failed: {e}")))?;

        watcher
            .watch(&self.path, RecursiveMode::NonRecursive)
            .map_err(|e| aurora_core::AuroraError::Plugin(format!("watch failed: {e}")))?;

        self._watcher = Some(watcher);
        Ok(())
    }

    pub fn save(&self, theme: &Theme) -> Result<()> {
        let json = serde_json::to_string_pretty(theme)?;
        std::fs::write(&self.path, json)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aurora_core::EventBus;
    use std::io::Write;

    #[test]
    fn load_missing_file_falls_back_to_default() {
        let bus = EventBus::new(4);
        let engine = ThemeEngine::load("/tmp/aurora_nonexistent_theme.json", bus).unwrap();
        assert_eq!(engine.current().name, "aurora-dark");
    }

    #[test]
    fn load_existing_theme_file() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("aurora_theme_test_{}.json", std::process::id()));
        let mut theme = Theme::default();
        theme.name = "custom-theme".into();
        std::fs::write(&path, serde_json::to_string(&theme).unwrap()).unwrap();

        let bus = EventBus::new(4);
        let engine = ThemeEngine::load(&path, bus).unwrap();
        assert_eq!(engine.current().name, "custom-theme");

        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn save_writes_valid_json() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("aurora_theme_save_{}.json", std::process::id()));
        let bus = EventBus::new(4);
        let engine = ThemeEngine::load(&path, bus).unwrap();

        let mut theme = Theme::default();
        theme.radius = 99;
        engine.save(&theme).unwrap();

        let reloaded = ThemeEngine::read_theme(&path).unwrap();
        assert_eq!(reloaded.radius, 99);

        std::fs::remove_file(&path).ok();
    }
}