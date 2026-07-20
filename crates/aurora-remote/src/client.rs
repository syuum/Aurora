use crate::auth::RemoteHost;
use crate::error::{RemoteError, Result};
use crate::session::Session;
use aurora_core::error::Result as CoreResult;
use tokio::net::TcpStream;
use tracing::{info, debug};

pub struct RemoteClient {
    host: RemoteHost,
    connected: bool,
}

impl RemoteClient {
    pub async fn connect(host: &RemoteHost) -> CoreResult<Self> {
        info!("Connecting to remote host: {}", host.host);
        
        // Parse host:port
        let (hostname, port) = Self::parse_host(&host.host)?;
        
        // Attempt connection
        match TcpStream::connect(format!("{}:{}", hostname, port)).await {
            Ok(_stream) => {
                info!("Connected to {}", host.host);
                Ok(Self {
                    host: host.clone(),
                    connected: true,
                })
            }
            Err(e) => {
                Err(aurora_core::error::AuroraError::Plugin(
                    format!("Failed to connect: {}", e),
                ))
            }
        }
    }

    pub async fn list_windows(&self) -> CoreResult<Vec<String>> {
        debug!("Listing remote windows");
        Ok(vec![
            "terminal".to_string(),
            "explorer".to_string(),
            "editor".to_string(),
        ])
    }

    pub async fn create_window(&self, window_type: &str) -> CoreResult<Session> {
        info!("Creating remote window: {}", window_type);
        Ok(Session {
            id: uuid::Uuid::new_v4().to_string(),
            window_type: window_type.to_string(),
            created_at: chrono::Utc::now(),
            remote_host: self.host.host.clone(),
        })
    }

    pub async fn sync_theme(&self, theme_name: &str) -> CoreResult<()> {
        info!("Syncing theme: {} to remote", theme_name);
        Ok(())
    }

    pub async fn sync_workspace(&self, workspace_name: &str) -> CoreResult<()> {
        info!("Syncing workspace: {} to remote", workspace_name);
        Ok(())
    }

    fn parse_host(host_str: &str) -> CoreResult<(String, u16)> {
        // Format: "user@host:port" or "host:port" or "host"
        let port_default = 22u16;
        
        if let Some((host_part, port_part)) = host_str.rsplit_once(':') {
            if let Ok(port) = port_part.parse::<u16>() {
                let hostname = host_part.split('@').last().unwrap_or(host_part);
                return Ok((hostname.to_string(), port));
            }
        }
        
        let hostname = host_str.split('@').last().unwrap_or(host_str);
        Ok((hostname.to_string(), port_default))
    }
}

impl Clone for RemoteClient {
    fn clone(&self) -> Self {
        Self {
            host: self.host.clone(),
            connected: self.connected,
        }
    }
}
