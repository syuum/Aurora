use crate::registry::PluginEntry;
use aurora_core::error::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Cache {
    cache_dir: PathBuf,
}

impl Cache {
    pub fn new(cache_dir: &Path) -> Result<Self> {
        fs::create_dir_all(cache_dir)?;
        Ok(Self {
            cache_dir: cache_dir.to_path_buf(),
        })
    }

    pub fn store(&self, plugin_id: &str, version: &str, data: &[u8]) -> Result<()> {
        let plugin_dir = self.cache_dir.join(plugin_id);
        fs::create_dir_all(&plugin_dir)?;
        
        let file_path = plugin_dir.join(format!("{}.aurora", version));
        fs::write(file_path, data)?;
        
        // Write metadata
        let metadata_path = plugin_dir.join("metadata.json");
        let metadata = serde_json::json!({
            "id": plugin_id,
            "version": version,
            "installed_at": chrono::Utc::now().to_rfc3339(),
        });
        fs::write(metadata_path, serde_json::to_string_pretty(&metadata)?)?;
        
        Ok(())
    }

    pub fn retrieve(&self, plugin_id: &str, version: &str) -> Result<Vec<u8>> {
        let file_path = self.cache_dir.join(plugin_id).join(format!("{}.aurora", version));
        Ok(fs::read(&file_path)?)
    }

    pub fn delete(&self, plugin_id: &str) -> Result<()> {
        let plugin_dir = self.cache_dir.join(plugin_id);
        if plugin_dir.exists() {
            fs::remove_dir_all(plugin_dir)?;
        }
        Ok(())
    }

    pub fn list_installed(&self) -> Result<Vec<PluginEntry>> {
        let mut entries = Vec::new();
        
        if self.cache_dir.exists() {
            for entry in fs::read_dir(&self.cache_dir)? {
                let entry = entry?;
                let path = entry.path();
                
                if path.is_dir() {
                    if let Some(plugin_id) = path.file_name().and_then(|n| n.to_str()) {
                        let metadata_path = path.join("metadata.json");
                        if metadata_path.exists() {
                            if let Ok(content) = fs::read_to_string(&metadata_path) {
                                if let Ok(meta) = serde_json::from_str::<serde_json::Value>(&content) {
                                    entries.push(PluginEntry {
                                        id: meta["id"].as_str().unwrap_or(plugin_id).to_string(),
                                        name: plugin_id.to_string(),
                                        description: "Installed plugin".to_string(),
                                        author: "Unknown".to_string(),
                                        latest_version: meta["version"].as_str().unwrap_or("0.1.0").to_string(),
                                        download_url: String::new(),
                                        repository: None,
                                        license: "Unknown".to_string(),
                                        downloads: 0,
                                        rating: 0.0,
                                        tags: vec![],
                                        created_at: String::new(),
                                        updated_at: meta["installed_at"].as_str().unwrap_or("").to_string(),
                                        capabilities: vec![],
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(entries)
    }

    pub fn get_cache_size(&self) -> Result<u64> {
        let mut total = 0u64;
        
        if self.cache_dir.exists() {
            for entry in fs::read_dir(&self.cache_dir)? {
                let entry = entry?;
                let metadata = entry.metadata()?;
                if metadata.is_file() {
                    total += metadata.len();
                } else if metadata.is_dir() {
                    total += self.dir_size(&entry.path())?;
                }
            }
        }

        Ok(total)
    }

    fn dir_size(&self, path: &Path) -> Result<u64> {
        let mut total = 0u64;
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let metadata = entry.metadata()?;
            if metadata.is_file() {
                total += metadata.len();
            } else if metadata.is_dir() {
                total += self.dir_size(&entry.path())?;
            }
        }
        Ok(total)
    }
}
