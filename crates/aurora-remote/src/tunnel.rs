use crate::error::Result;
use std::net::SocketAddr;
use tracing::info;

pub struct Tunnel {
    local_addr: SocketAddr,
    remote_addr: String,
    is_encrypted: bool,
}

impl Tunnel {
    pub fn new(local_addr: SocketAddr, remote_addr: String, encrypt: bool) -> Self {
        Self {
            local_addr,
            remote_addr,
            is_encrypted: encrypt,
        }
    }

    pub async fn establish(&self) -> Result<()> {
        info!(
            "Establishing tunnel from {} to {} (encrypted: {})",
            self.local_addr, self.remote_addr, self.is_encrypted
        );
        Ok(())
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    pub fn remote_addr(&self) -> &str {
        &self.remote_addr
    }

    pub fn is_encrypted(&self) -> bool {
        self.is_encrypted
    }
}
