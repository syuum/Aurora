use aurora_core::error::Result;
use std::path::PathBuf;
use tracing::info;

pub struct IpcClient {
    socket_path: PathBuf,
}

impl IpcClient {
    pub fn new(socket_path: PathBuf) -> Self {
        Self { socket_path }
    }

    pub async fn connect(&self) -> Result<()> {
        info!("Connecting to IPC server: {:?}", self.socket_path);
        Ok(())
    }
}
