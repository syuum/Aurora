pub mod registry;
pub mod repository;
pub mod metadata;
pub mod publish;
pub mod search;
pub mod downloader;
pub mod cache;

pub use registry::{Registry, PluginEntry};
pub use repository::Repository;
pub use metadata::PluginMetadata;
pub use publish::PublishRequest;
pub use search::{SearchQuery, SearchResult};
pub use downloader::Downloader;
pub use cache::Cache;

use aurora_core::error::Result;
use std::path::Path;

pub struct Marketplace {
    registry: Registry,
    cache: Cache,
    downloader: Downloader,
}

impl Marketplace {
    pub fn new(cache_dir: &Path) -> Result<Self> {
        Ok(Self {
            registry: Registry::load(cache_dir)?,
            cache: Cache::new(cache_dir)?,
            downloader: Downloader::new(),
        })
    }

    pub async fn search(&self, query: SearchQuery) -> Result<Vec<SearchResult>> {
        search::search(&self.registry, query)
    }

    pub async fn install(&mut self, plugin_id: &str, version: Option<&str>) -> Result<()> {
        let entry = self.registry.find(plugin_id)?;
        let version = version.unwrap_or(&entry.latest_version);
        
        let plugin_data = self.downloader.download(&entry.download_url, version).await?;
        self.cache.store(plugin_id, version, &plugin_data)?;
        
        Ok(())
    }

    pub async fn publish(&self, request: PublishRequest) -> Result<()> {
        publish::publish(request).await
    }

    pub fn get_installed(&self) -> Result<Vec<PluginEntry>> {
        self.cache.list_installed()
    }

    pub fn remove(&mut self, plugin_id: &str) -> Result<()> {
        self.cache.delete(plugin_id)
    }
}
