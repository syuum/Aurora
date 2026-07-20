use thiserror::Error;

#[derive(Debug, Error)]
pub enum HostError {
    #[error("failed to load library: {0}")]
    LoadFailed(String),

    #[error("symbol not found: {0}")]
    SymbolNotFound(String),

    #[error("dependency unresolved: {plugin} requires {dependency} ({version_req})")]
    DependencyUnresolved { plugin: String, dependency: String, version_req: String },

    #[error("version conflict: {plugin} requires {dependency} {version_req}, found {found}")]
    VersionConflict { plugin: String, dependency: String, version_req: String, found: String },

    #[error("capability denied: {0}")]
    CapabilityDenied(String),

    #[error("core error: {0}")]
    Core(#[from] aurora_core::AuroraError),
}

pub type Result<T> = std::result::Result<T, HostError>;