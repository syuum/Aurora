use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuroraError {
    #[error("permission denied: {0}")]
    PermissionDenied(String),

    #[error("window not found: {0:?}")]
    WindowNotFound(WindowId),

    #[error("plugin error: {0}")]
    Plugin(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("serde error: {0}")]
    Serde(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, AuroraError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct WindowId(pub u64);