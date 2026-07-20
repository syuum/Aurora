use crate::capability::Capability;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    Granted,
    Denied,
    Pending,
}

pub struct PermissionManager {
    permissions: HashMap<String, Vec<(Capability, Permission)>>,
}

impl PermissionManager {
    pub fn new() -> Self {
        Self {
            permissions: HashMap::new(),
        }
    }

    pub fn request(&mut self, plugin_id: &str, capability: Capability) -> aurora_core::error::Result<bool> {
        let entry = self.permissions.entry(plugin_id.to_string()).or_insert_with(Vec::new);
        
        // Check if already requested
        for (cap, perm) in entry.iter() {
            if cap == &capability {
                return Ok(*perm == Permission::Granted);
            }
        }
        
        // Add pending request
        entry.push((capability, Permission::Pending));
        Ok(false)
    }

    pub fn has_permission(&self, plugin_id: &str, capability: &Capability) -> bool {
        self.permissions
            .get(plugin_id)
            .and_then(|perms| {
                perms.iter().find(|(cap, _)| cap == capability).map(|(_, perm)| *perm == Permission::Granted)
            })
            .unwrap_or(false)
    }

    pub fn grant(&mut self, plugin_id: &str, capability: Capability) {
        let entry = self.permissions.entry(plugin_id.to_string()).or_insert_with(Vec::new);
        
        for (cap, perm) in entry.iter_mut() {
            if cap == &capability {
                *perm = Permission::Granted;
                return;
            }
        }
        
        entry.push((capability, Permission::Granted));
    }

    pub fn revoke(&mut self, plugin_id: &str, capability: &Capability) {
        if let Some(entry) = self.permissions.get_mut(plugin_id) {
            entry.retain(|(cap, _)| cap != capability);
        }
    }

    pub fn list_permissions(&self, plugin_id: &str) -> Vec<(Capability, Permission)> {
        self.permissions
            .get(plugin_id)
            .cloned()
            .unwrap_or_default()
    }
}
