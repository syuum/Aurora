use crate::error::Result;
use tokio::net::TcpListener;
use tracing::info;

pub struct RemoteServer {
    listener: Option<TcpListener>,
    port: u16,
}

impl RemoteServer {
    pub async fn new(port: u16) -> Result<Self> {
        let listener = TcpListener::bind(format!("127.0.0.1:{}", port)).await?;
        info!("Remote server listening on port {}", port);
        
        Ok(Self {
            listener: Some(listener),
            port,
        })
    }

    pub async fn start(&mut self) -> Result<()> {
        if let Some(ref listener) = self.listener {
            loop {
                match listener.accept().await {
                    Ok((_socket, addr)) => {
                        info!("Accepted connection from: {}", addr);
                        // Handle incoming connection
                    }
                    Err(e) => {
                        tracing::error!("Error accepting connection: {}", e);
                    }
                }
            }
        }
        Ok(())
    }

    pub fn port(&self) -> u16 {
        self.port
    }
}
