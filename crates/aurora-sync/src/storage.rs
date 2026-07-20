use aurora_core::error::Result;
use serde_json::json;
use std::path::PathBuf;
use chrono::Utc;

pub struct SyncStorage {
    data_dir: PathBuf,
}

impl SyncStorage {
    pub fn new(data_dir: &PathBuf) -> Result<Self> {
        Ok(Self {
            data_dir: data_dir.clone(),
        })
    }

    pub async fn save_sync_state(&self) -> Result<()> {
        let state = json!({
            "last_sync": Utc::now().to_rfc3339(),
            "config_hash": "abc123",
            "theme_hash": "def456",
            "workspace_hash": "ghi789",
        });
        
        let path = self.data_dir.join("sync_state.json");
        std::fs::write(&path, serde_json::to_string_pretty(&state)?)?;
        Ok(())
    }

    pub async fn load_sync_state(&self) -> Result<serde_json::Value> {
        let path = self.data_dir.join("sync_state.json");
        if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            Ok(serde_json::from_str(&content)?)
        } else {
            Ok(json!({}))
        }
    }
}
