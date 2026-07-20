use std::collections::HashMap;
use std::path::{Path, PathBuf};

use aurora_core::Result;

use crate::schema::{WorkspaceSnapshot, SavedWindow, DockState};

/// Workspaceの保存/読込/一覧管理を行う。
/// 「ワンクリックで復元」の要件は、上位層(aurora-shell)が
/// `load(name)` の結果を使ってWindowManagerへ`open_window`を並べて呼ぶ形で実現する
/// (このクレート自体はWM/AuroraWindowに依存しない: 疎結合を保つ)。
pub struct WorkspaceStore {
    dir: PathBuf,
}

impl WorkspaceStore {
    pub fn new(dir: impl AsRef<Path>) -> Result<Self> {
        let dir = dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    fn path_for(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{}.json", sanitize(name)))
    }

    pub fn save(&self, snapshot: &WorkspaceSnapshot) -> Result<()> {
        let json = serde_json::to_string_pretty(snapshot)?;
        std::fs::write(self.path_for(&snapshot.name), json)?;
        Ok(())
    }

    pub fn load(&self, name: &str) -> Result<WorkspaceSnapshot> {
        let content = std::fs::read_to_string(self.path_for(name))?;
        let snapshot = serde_json::from_str(&content)?;
        Ok(snapshot)
    }

    pub fn list(&self) -> Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&self.dir)? {
            let entry = entry?;
            if let Some(stem) = entry.path().file_stem().and_then(|s| s.to_str()) {
                if entry.path().extension().and_then(|e| e.to_str()) == Some("json") {
                    names.push(stem.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn delete(&self, name: &str) -> Result<()> {
        let path = self.path_for(name);
        if path.exists() {
            std::fs::remove_file(path)?;
        }
        Ok(())
    }

    /// 全Workspaceをキャッシュとして読み込む(Launcher検索用途などで使用)
    pub fn load_all(&self) -> Result<HashMap<String, WorkspaceSnapshot>> {
        let mut map = HashMap::new();
        for name in self.list()? {
            if let Ok(snap) = self.load(&name) {
                map.insert(name, snap);
            }
        }
        Ok(map)
    }
}

/// ファイル名に使えない文字を除去する簡易サニタイズ
fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_store() -> WorkspaceStore {
        let dir = std::env::temp_dir().join(format!("aurora_ws_test_{}", uuid_like()));
        WorkspaceStore::new(dir).unwrap()
    }

    fn uuid_like() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64
    }

    fn sample_snapshot(name: &str) -> WorkspaceSnapshot {
        WorkspaceSnapshot {
            name: name.into(),
            theme_name: "aurora-dark".into(),
            windows: vec![SavedWindow {
                app_id: "aurora.terminal".into(),
                x: 0, y: 0, w: 80, h: 24,
                z_index: 1,
                minimized: false,
                maximized: false,
                always_on_top: false,
                app_state: serde_json::json!({ "cwd": "/home/user" }),
            }],
            dock: DockState::default(),
        }
    }

    #[test]
    fn save_and_load_roundtrip() {
        let store = tmp_store();
        let snap = sample_snapshot("dev");
        store.save(&snap).unwrap();

        let loaded = store.load("dev").unwrap();
        assert_eq!(loaded.name, "dev");
        assert_eq!(loaded.windows.len(), 1);
        assert_eq!(loaded.windows[0].app_id, "aurora.terminal");
    }

    #[test]
    fn list_returns_saved_workspace_names() {
        let store = tmp_store();
        store.save(&sample_snapshot("alpha")).unwrap();
        store.save(&sample_snapshot("beta")).unwrap();

        let names = store.list().unwrap();
        assert_eq!(names, vec!["alpha".to_string(), "beta".to_string()]);
    }

    #[test]
    fn delete_removes_workspace() {
        let store = tmp_store();
        store.save(&sample_snapshot("temp")).unwrap();
        store.delete("temp").unwrap();

        assert!(store.load("temp").is_err());
    }

    #[test]
    fn sanitize_prevents_path_traversal_chars() {
        let store = tmp_store();
        let mut snap = sample_snapshot("../../etc/passwd");
        snap.name = "../../etc/passwd".into();
        // saveは常にpath_for()でサニタイズされたファイル名を使うため、
        // 意図しないパスへの書き込みにはならない
        store.save(&snap).unwrap();
        let names = store.list().unwrap();
        assert!(names.iter().all(|n| !n.contains("..")));
    }
}