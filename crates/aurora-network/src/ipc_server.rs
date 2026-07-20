use aurora_core::error::Result;
use std::path::PathBuf;
use tracing::info;

pub struct IpcServer {
    socket_path: PathBuf,
}

impl IpcServer {
    pub fn new(socket_path: PathBuf) -> Result<Self> {
        Ok(Self { socket_path })
    }

    pub async fn listen(&self) -> Result<()> {
        info!("IPC server listening on: {:?}", self.socket_path);
        Ok(())
    }
}
