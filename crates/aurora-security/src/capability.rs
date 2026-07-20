use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Capability {
    Filesystem { read: bool, write: bool },
    Network { dns: bool, http: bool, websocket: bool },
    Process { spawn: bool, shell: bool },
    Window,
    Notification,
    Storage { kv: bool, sqlite: bool },
    Clipboard { read: bool, write: bool },
    SystemInfo,
}

impl Capability {
    pub fn description(&self) -> &'static str {
        match self {
            Capability::Filesystem { .. } => "Access to filesystem",
            Capability::Network { .. } => "Network access",
            Capability::Process { .. } => "Process execution",
            Capability::Window => "Window creation",
            Capability::Notification => "Send notifications",
            Capability::Storage { .. } => "Storage access",
            Capability::Clipboard { .. } => "Clipboard access",
            Capability::SystemInfo => "System information access",
        }
    }

    pub fn is_dangerous(&self) -> bool {
        matches!(
            self,
            Capability::Filesystem { write: true, .. }
                | Capability::Process { shell: true, .. }
                | Capability::Clipboard { write: true, .. }
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct CapabilitySet {
    pub capabilities: std::collections::HashSet<Capability>,
}

impl CapabilitySet {
    pub fn new() -> Self {
        Self {
            capabilities: std::collections::HashSet::new(),
        }
    }

    pub fn add(&mut self, capability: Capability) {
        self.capabilities.insert(capability);
    }

    pub fn has(&self, capability: &Capability) -> bool {
        self.capabilities.contains(capability)
    }

    pub fn remove(&mut self, capability: &Capability) {
        self.capabilities.remove(capability);
    }

    pub fn list(&self) -> Vec<Capability> {
        self.capabilities.iter().cloned().collect()
    }
}
