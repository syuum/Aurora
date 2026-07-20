pub mod client;
pub mod server;
pub mod tunnel;
pub mod proxy;
pub mod window_sync;
pub mod session;
pub mod auth;
pub mod compression;
pub mod error;

pub use client::RemoteClient;
pub use server::RemoteServer;
pub use tunnel::Tunnel;
pub use proxy::EventProxy;
pub use session::Session;
pub use auth::{AuthMethod, RemoteHost};
pub use error::{RemoteError, Result};

use aurora_core::error::Result as CoreResult;
use std::path::PathBuf;

/// リモートワークスペース管理
pub struct RemoteWorkspace {
    client: RemoteClient,
    sessions: Vec<Session>,
    cache_dir: PathBuf,
}

impl RemoteWorkspace {
    pub async fn connect(host: RemoteHost, cache_dir: PathBuf) -> CoreResult<Self> {
        let client = RemoteClient::connect(&host).await?;
        
        Ok(Self {
            client,
            sessions: Vec::new(),
            cache_dir,
        })
    }

    pub async fn list_remote_windows(&self) -> CoreResult<Vec<String>> {
        self.client.list_windows().await
    }

    pub async fn open_remote_window(&mut self, window_type: &str) -> CoreResult<Session> {
        let session = self.client.create_window(window_type).await?;
        self.sessions.push(session.clone());
        Ok(session)
    }

    pub async fn sync_theme(&self, theme_name: &str) -> CoreResult<()> {
        self.client.sync_theme(theme_name).await
    }

    pub async fn sync_workspace(&self, workspace_name: &str) -> CoreResult<()> {
        self.client.sync_workspace(workspace_name).await
    }

    pub fn list_sessions(&self) -> Vec<Session> {
        self.sessions.clone()
    }
}
