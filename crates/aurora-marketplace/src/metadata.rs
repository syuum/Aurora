use serde::{Deserialize, Serialize};
use std::path::Path;
use std::fs;
use aurora_core::error::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMetadata {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub license: String,
    pub repository: Option<String>,
    pub homepage: Option<String>,
    pub documentation: Option<String>,
    pub keywords: Vec<String>,
    pub categories: Vec<String>,
    pub capabilities: PluginCapabilities,
    pub dependencies: Vec<PluginDependency>,
    pub entry_point: String, // e.g., "main.rs" or "plugin.lua"
    pub plugin_type: PluginType,
    pub min_aurora_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PluginType {
    Rust,
    Lua,
    JavaScript,
    TypeScript,
    WASM,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginCapabilities {
    pub filesystem: bool,
    pub network: bool,
    pub process: bool,
    pub window: bool,
    pub notification: bool,
    pub storage: bool,
    pub clipboard: bool,
    pub system_info: bool,
}

impl Default for PluginCapabilities {
    fn default() -> Self {
        Self {
            filesystem: false,
            network: false,
            process: false,
            window: true,
            notification: true,
            storage: true,
            clipboard: false,
            system_info: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDependency {
    pub id: String,
    pub version: String,
    pub optional: bool,
}

impl PluginMetadata {
    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&content)?)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn verify_capabilities(&self) -> Vec<String> {
        let mut warnings = Vec::new();
        
        if self.capabilities.network && !self.capabilities.storage {
            warnings.push(
                "Plugin requests network access but no storage: consider adding storage capability"
                    .to_string(),
            );
        }

        if self.capabilities.process && !self.capabilities.filesystem {
            warnings.push(
                "Plugin requests process access but no filesystem: consider adding filesystem capability"
                    .to_string(),
            );
        }

        warnings
    }
}
