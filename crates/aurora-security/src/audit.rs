use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use crate::capability::Capability;
use crate::permission::Permission;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: DateTime<Utc>,
    pub event_type: AuditEventType,
    pub plugin_id: String,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuditEventType {
    PluginInstalled,
    PluginRemoved,
    PluginStarted,
    PluginCrashed,
    CapabilityRequested(Capability),
    CapabilityGranted(Capability),
    CapabilityDenied(Capability),
    CapabilityUsed(Capability),
    SecurityViolation,
}

pub struct AuditLog {
    entries: Vec<AuditEntry>,
}

impl AuditLog {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn add_entry(&mut self, entry: AuditEntry) {
        self.entries.push(entry);
        
        // Keep only last 10000 entries
        if self.entries.len() > 10000 {
            self.entries.drain(0..self.entries.len() - 10000);
        }
    }

    pub fn entries(&self) -> Vec<AuditEntry> {
        self.entries.clone()
    }

    pub fn filter_by_plugin(&self, plugin_id: &str) -> Vec<AuditEntry> {
        self.entries
            .iter()
            .filter(|e| e.plugin_id == plugin_id)
            .cloned()
            .collect()
    }

    pub fn filter_by_type(&self, event_type: &AuditEventType) -> Vec<AuditEntry> {
        self.entries
            .iter()
            .filter(|e| std::mem::discriminant(&e.event_type) == std::mem::discriminant(event_type))
            .cloned()
            .collect()
    }

    pub fn get_recent(&self, count: usize) -> Vec<AuditEntry> {
        self.entries
            .iter()
            .rev()
            .take(count)
            .cloned()
            .collect()
    }
}
