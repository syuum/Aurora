pub mod signature;
pub mod keyring;
pub mod capability;
pub mod permission;
pub mod audit;
pub mod sandbox;

pub use signature::{Signature, SignatureVerifier};
pub use keyring::{Keyring, KeyPair};
pub use capability::{Capability, CapabilitySet};
pub use permission::{Permission, PermissionManager};
pub use audit::{AuditLog, AuditEntry};
pub use sandbox::{SandboxConfig, Sandbox};

use aurora_core::error::Result;

pub struct SecurityManager {
    keyring: Keyring,
    permission_manager: PermissionManager,
    audit_log: AuditLog,
}

impl SecurityManager {
    pub fn new() -> Result<Self> {
        Ok(Self {
            keyring: Keyring::new()?,
            permission_manager: PermissionManager::new(),
            audit_log: AuditLog::new(),
        })
    }

    pub fn verify_signature(&self, data: &[u8], signature: &str, public_key: &str) -> Result<bool> {
        let verifier = SignatureVerifier::new(public_key)?;
        verifier.verify(data, signature)
    }

    pub fn request_permission(&mut self, plugin_id: &str, capability: Capability) -> Result<bool> {
        self.permission_manager.request(plugin_id, capability)
    }

    pub fn check_permission(&self, plugin_id: &str, capability: &Capability) -> bool {
        self.permission_manager.has_permission(plugin_id, capability)
    }

    pub fn grant_permission(&mut self, plugin_id: &str, capability: Capability) -> Result<()> {
        self.permission_manager.grant(plugin_id, capability);
        Ok(())
    }

    pub fn revoke_permission(&mut self, plugin_id: &str, capability: &Capability) -> Result<()> {
        self.permission_manager.revoke(plugin_id, capability);
        Ok(())
    }

    pub fn log_event(&mut self, entry: AuditEntry) {
        self.audit_log.add_entry(entry);
    }

    pub fn get_audit_log(&self) -> Vec<AuditEntry> {
        self.audit_log.entries()
    }
}
