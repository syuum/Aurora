use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use aurora_core::error::{Result, AuroraError};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub latest_version: String,
    pub download_url: String,
    pub repository: Option<String>,
    pub license: String,
    pub downloads: u64,
    pub rating: f32,
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    pub capabilities: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Registry {
    plugins: HashMap<String, PluginEntry>,
    last_sync: String,
}

impl Registry {
    pub fn new() -> Self {
        Self {
            plugins: HashMap::new(),
            last_sync: chrono::Utc::now().to_rfc3339(),
        }
    }

    pub fn load(cache_dir: &Path) -> Result<Self> {
        let registry_path = cache_dir.join("registry.json");
        if registry_path.exists() {
            let content = fs::read_to_string(&registry_path)?;
            Ok(serde_json::from_str(&content)?)
        } else {
            Ok(Self::new())
        }
    }

    pub fn save(&self, cache_dir: &Path) -> Result<()> {
        let registry_path = cache_dir.join("registry.json");
        let content = serde_json::to_string_pretty(self)?;
        fs::write(registry_path, content)?;
        Ok(())
    }

    pub fn add(&mut self, entry: PluginEntry) {
        self.plugins.insert(entry.id.clone(), entry);
        self.last_sync = chrono::Utc::now().to_rfc3339();
    }

    pub fn find(&self, id: &str) -> Result<PluginEntry> {
        self.plugins
            .get(id)
            .cloned()
            .ok_or_else(|| AuroraError::Plugin(format!("Plugin not found: {}", id)))
    }

    pub fn list(&self) -> Vec<PluginEntry> {
        self.plugins.values().cloned().collect()
    }

    pub fn search(&self, query: &str) -> Vec<PluginEntry> {
        let q = query.to_lowercase();
        self.plugins
            .values()
            .filter(|p| {
                p.name.to_lowercase().contains(&q)
                    || p.description.to_lowercase().contains(&q)
                    || p.tags.iter().any(|tag| tag.to_lowercase().contains(&q))
            })
            .cloned()
            .collect()
    }

    pub fn list_by_tag(&self, tag: &str) -> Vec<PluginEntry> {
        self.plugins
            .values()
            .filter(|p| p.tags.contains(&tag.to_string()))
            .cloned()
            .collect()
    }

    pub fn top_rated(&self, limit: usize) -> Vec<PluginEntry> {
        let mut plugins: Vec<_> = self.plugins.values().cloned().collect();
        plugins.sort_by(|a, b| b.rating.partial_cmp(&a.rating).unwrap());
        plugins.truncate(limit);
        plugins
    }

    pub fn most_downloaded(&self, limit: usize) -> Vec<PluginEntry> {
        let mut plugins: Vec<_> = self.plugins.values().cloned().collect();
        plugins.sort_by(|a, b| b.downloads.cmp(&a.downloads));
        plugins.truncate(limit);
        plugins
    }
}
