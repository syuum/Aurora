use serde::{Deserialize, Serialize};
use crate::capability::CapabilitySet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxConfig {
    pub plugin_id: String,
    pub memory_limit_mb: u32,
    pub cpu_limit_percent: u32,
    pub timeout_seconds: u32,
    pub capabilities: Vec<String>,
    pub allow_network: bool,
    pub allow_filesystem_write: bool,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            plugin_id: String::new(),
            memory_limit_mb: 256,
            cpu_limit_percent: 50,
            timeout_seconds: 30,
            capabilities: vec![],
            allow_network: false,
            allow_filesystem_write: false,
        }
    }
}

pub struct Sandbox {
    config: SandboxConfig,
    capability_set: CapabilitySet,
}

impl Sandbox {
    pub fn new(config: SandboxConfig) -> Self {
        Self {
            config,
            capability_set: CapabilitySet::new(),
        }
    }

    pub fn is_allowed_network(&self) -> bool {
        self.config.allow_network
    }

    pub fn is_allowed_filesystem_write(&self) -> bool {
        self.config.allow_filesystem_write
    }

    pub fn memory_limit(&self) -> u32 {
        self.config.memory_limit_mb
    }

    pub fn cpu_limit(&self) -> u32 {
        self.config.cpu_limit_percent
    }

    pub fn timeout(&self) -> u32 {
        self.config.timeout_seconds
    }
}
