use thiserror::Error;
use aurora_core::error::AuroraError;

#[derive(Error, Debug)]
pub enum RemoteError {
    #[error("Connection error: {0}")]
    ConnectionError(String),

    #[error("Authentication failed: {0}")]
    AuthenticationError(String),

    #[error("SSH error: {0}")]
    SshError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Remote error: {0}")]
    RemoteError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Send error")]
    SendError,
}

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

impl From<RemoteError> for AuroraError {
    fn from(err: RemoteError) -> Self {
        AuroraError::Plugin(err.to_string())
    }
}
