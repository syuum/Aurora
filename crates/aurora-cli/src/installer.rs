use aurora_core::error::Result;
use std::path::Path;

pub struct PluginInstaller {
    cache_dir: std::path::PathBuf,
}

impl PluginInstaller {
    pub fn new() -> Result<Self> {
        let cache_dir = dirs::home_dir()
            .ok_or(aurora_core::error::AuroraError::Plugin(
                "Could not determine home directory".to_string(),
            ))?
            .join(".cache")
            .join("aurora")
            .join("plugins");

        Ok(Self { cache_dir })
    }

    pub fn get_cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    pub fn get_plugin_dir(&self, plugin_id: &str) -> std::path::PathBuf {
        self.cache_dir.join(plugin_id)
    }
}
